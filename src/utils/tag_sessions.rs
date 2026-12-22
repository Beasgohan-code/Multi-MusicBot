//! Process-local ownership for bounded tag-all jobs (not durable membership data).
use dashmap::{DashMap, mapref::entry::Entry};
use std::sync::{Arc, atomic::{AtomicUsize, Ordering}};
use tokio_util::sync::CancellationToken;

#[derive(Default, Clone)]
pub struct TagSessions {
    entries: Arc<DashMap<i64, Arc<Progress>>>,
}
struct Progress {
    stop: CancellationToken,
    total: AtomicUsize,
    confirmed: AtomicUsize,
}
#[derive(Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub total: usize,
    pub confirmed: usize,
    pub cancelled: bool,
}
/// Only this lease may remove its session, including on preparation failure/panic.
pub struct TagSession {
    chat: i64,
    entries: Arc<DashMap<i64, Arc<Progress>>>,
    progress: Arc<Progress>,
}
impl TagSessions {
    pub fn start(&self, chat: i64) -> Option<TagSession> {
        match self.entries.entry(chat) {
            Entry::Occupied(_) => None,
            Entry::Vacant(entry) => {
                let progress = Arc::new(Progress {
                    stop: CancellationToken::new(), total: AtomicUsize::new(0),
                    confirmed: AtomicUsize::new(0),
                });
                entry.insert(Arc::clone(&progress));
                Some(TagSession {chat, entries: Arc::clone(&self.entries), progress})
            }
        }
    }
    pub fn cancel(&self, chat: i64) -> bool {
        match self.entries.get(&chat) {
            Some(progress) => { progress.stop.cancel(); true },
            None => false,
        }
    }
    pub fn snapshot(&self, chat: i64) -> Option<Snapshot> {
        self.entries.get(&chat).map(|entry| snapshot(&entry))
    }
}
fn snapshot(progress: &Progress) -> Snapshot {
    Snapshot { total: progress.total.load(Ordering::SeqCst),
        confirmed: progress.confirmed.load(Ordering::SeqCst), cancelled: progress.stop.is_cancelled() }
}
impl TagSession {
    pub fn set_total(&self, total: usize) { self.progress.total.store(total,Ordering::SeqCst); }
    pub fn confirm(&self, count: usize) { self.progress.confirmed.fetch_add(count,Ordering::SeqCst); }
    pub fn is_cancelled(&self) -> bool { self.progress.stop.is_cancelled() }
    pub async fn cancelled(&self) { self.progress.stop.cancelled().await; }
    pub fn snapshot(&self) -> Snapshot { snapshot(&self.progress) }
}
impl Drop for TagSession {
    fn drop(&mut self) {
        self.entries.remove_if(&self.chat,|_,current|Arc::ptr_eq(current,&self.progress));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn duplicate_cancel_restart_and_cross_chat_ownership() {
        let registry = TagSessions::default();
        let first = registry.start(-1).unwrap();
        assert!(registry.start(-1).is_none());
        assert!(registry.start(-2).is_some());
        first.set_total(12);
        first.confirm(5);
        assert_eq!(registry.snapshot(-1).unwrap(),Snapshot{total:12,confirmed:5,cancelled:false});
        assert!(!registry.cancel(-2)); // its lease already dropped
        assert!(registry.cancel(-1));
        assert!(first.is_cancelled());
        // Cancellation does not release ownership while an API call may be active.
        assert!(registry.start(-1).is_none());
        drop(first);
        assert!(registry.snapshot(-1).is_none());
        let next = registry.start(-1).unwrap();
        assert_eq!(next.snapshot().confirmed,0);
        assert!(!next.is_cancelled());
    }
    #[tokio::test]
    async fn concurrent_start_has_one_owner_and_cancel_wakes_waiter() {
        let registry = TagSessions::default();
        let mut tasks = Vec::new();
        for _ in 0..16 {
            let registry = registry.clone();
            tasks.push(tokio::spawn(async move {registry.start(-1)}));
        }
        let mut leases = Vec::new();
        for task in tasks { if let Some(lease) = task.await.unwrap() {leases.push(lease);} }
        assert_eq!(leases.len(),1);
        registry.cancel(-1);
        tokio::time::timeout(std::time::Duration::from_secs(1),leases[0].cancelled()).await.unwrap();
        drop(leases);
        assert!(registry.start(-1).is_some());
    }
    #[tokio::test]
    async fn aborted_worker_releases_ownership_before_restart() {
        let registry = TagSessions::default();
        let lease = registry.start(-42).unwrap();
        let worker = tokio::spawn(async move {
            let _lease = lease;
            std::future::pending::<()>().await;
        });
        worker.abort();
        assert!(worker.await.unwrap_err().is_cancelled());
        let next = registry.start(-42).expect("aborted worker must release ownership");
        assert!(!next.is_cancelled());
        assert_eq!(next.snapshot().confirmed, 0);
        assert!(registry.start(-42).is_none());
    }

    #[tokio::test]
    async fn panicking_worker_releases_only_its_own_chat() {
        let registry = TagSessions::default();
        let lease = registry.start(-42).unwrap();
        let other = registry.start(-43).unwrap();
        let worker = tokio::spawn(async move {
            let _lease = lease;
            panic!("simulated worker panic");
        });
        assert!(worker.await.unwrap_err().is_panic());
        assert!(registry.start(-42).is_some());
        assert!(registry.start(-43).is_none());
        assert!(!other.is_cancelled());
    }

    #[test]
    fn completion_release_is_independent_of_notification_lifetime() {
        let registry = TagSessions::default();
        let lease = registry.start(-42).unwrap();
        lease.set_total(5);
        lease.confirm(5);
        let final_notice = lease.snapshot();
        drop(lease);
        let next = registry.start(-42).unwrap();
        assert_eq!(final_notice.confirmed, 5);
        assert_eq!(next.snapshot().confirmed, 0);
        assert!(registry.cancel(-42));
        assert!(next.is_cancelled());
        // Keeping a completion snapshot alive must not remove or cancel a new owner.
        drop(final_notice);
        assert!(registry.start(-42).is_none());
    }

}
