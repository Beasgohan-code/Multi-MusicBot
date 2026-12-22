//! Bounded deletion planning and process-local concurrency guard.
use dashmap::{DashMap, mapref::entry::Entry};
use once_cell::sync::Lazy;
use std::sync::Arc;
use tokio::sync::{OwnedSemaphorePermit,Semaphore};
pub const MAX_PURGE_IDS:usize=1_000;
#[derive(Debug,PartialEq,Eq)]
pub enum PlanError {InvalidRange,InvalidCount,TooLarge}
/// Optional count includes the replied message. Never spill beyond the command.
pub fn plan(from:i32,to:i32,args:&str)->Result<Vec<i32>,PlanError> {
    if from<=0 || to<=0 || from>to {return Err(PlanError::InvalidRange);}
    let available=(i64::from(to)-i64::from(from)+1) as usize;
    let count=if args.trim().is_empty(){available}else{
        if !args.trim().bytes().all(|byte|byte.is_ascii_digit()) {return Err(PlanError::InvalidCount);}
        let count=args.trim().parse::<usize>().map_err(|_|PlanError::InvalidCount)?;
        if count==0 {return Err(PlanError::InvalidCount);}
        count.min(available)
    };
    // Check requested count as well; oversized requests are rejected, not truncated.
    if count>MAX_PURGE_IDS || (!args.trim().is_empty() && args.trim().parse::<usize>().unwrap_or(usize::MAX)>MAX_PURGE_IDS) {
        return Err(PlanError::TooLarge);
    }
    let end=from.checked_add((count-1) as i32).ok_or(PlanError::InvalidRange)?;
    Ok((from..=end).collect())
}
pub fn may_delete(kind:&teloxide::types::ChatMemberKind)->bool {
    match kind {
        teloxide::types::ChatMemberKind::Owner(_)=>true,
        teloxide::types::ChatMemberKind::Administrator(admin)=>admin.can_delete_messages,
        _=>false,
    }
}
static SLOTS:Lazy<Arc<Semaphore>>=Lazy::new(||Arc::new(Semaphore::new(4)));
static CHATS:Lazy<DashMap<i64,()>>=Lazy::new(DashMap::new);
pub struct DeleteGuard {chat:i64,_permit:OwnedSemaphorePermit}
impl DeleteGuard {
    pub fn acquire(chat:i64)->Option<Self> {
        let permit=Arc::clone(&SLOTS).try_acquire_owned().ok()?;
        match CHATS.entry(chat) {
            Entry::Vacant(entry)=>{entry.insert(());Some(Self{chat,_permit:permit})},
            Entry::Occupied(_)=>None,
        }
    }
}
impl Drop for DeleteGuard {fn drop(&mut self){CHATS.remove(&self.chat);}}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plans_are_bounded_strict_and_never_cross_the_command() {
        assert_eq!(plan(5,8,""),Ok(vec![5,6,7,8]));
        assert_eq!(plan(5,8,"2"),Ok(vec![5,6]));
        assert_eq!(plan(5,8,"10"),Ok(vec![5,6,7,8]));
        assert_eq!(plan(1,i32::MAX,""),Err(PlanError::TooLarge));
        assert_eq!(plan(1,i32::MAX,"1000").unwrap().len(),1000);
        assert_eq!(plan(i32::MAX,i32::MAX,"1"),Ok(vec![i32::MAX]));
        for args in ["0","-1","+1","1 2","no","999999999999999999999999999"] {
            assert_eq!(plan(1,5,args),Err(PlanError::InvalidCount));
        }
        assert_eq!(plan(1,5,"1001"),Err(PlanError::TooLarge));
        for (a,b) in [(0,1),(-1,5),(8,5)] {assert_eq!(plan(a,b,""),Err(PlanError::InvalidRange));}
    }
    #[tokio::test]
    async fn guard_rejects_concurrent_same_chat_and_releases_on_cancellation() {
        let guard=DeleteGuard::acquire(-8001).unwrap();
        assert!(DeleteGuard::acquire(-8001).is_none());
        let other=DeleteGuard::acquire(-8002).unwrap();drop(other);
        let task=tokio::spawn(async move {let _guard=guard;std::future::pending::<()>().await;});
        task.abort();let _=task.await;
        let one=DeleteGuard::acquire(-8001).unwrap();
        let two=DeleteGuard::acquire(-8002).unwrap();
        let three=DeleteGuard::acquire(-8003).unwrap();
        let four=DeleteGuard::acquire(-8004).unwrap();
        assert!(DeleteGuard::acquire(-8005).is_none());
        drop((one,two,three,four));
        assert!(DeleteGuard::acquire(-8005).is_some());
    }
    #[test]
    fn member_without_delete_rights_is_rejected() {
        let member:teloxide::types::ChatMember=serde_json::from_value(serde_json::json!({
            "status":"member","user":{"id":7,"is_bot":false,"first_name":"User"}
        })).unwrap();
        assert!(!may_delete(&member.kind));
    }
}
