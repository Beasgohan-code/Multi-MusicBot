//! Opt-in antiflood upgrade. Settings are Mongo-acknowledged; counters are local.
use crate::core::database::{Database, collections};
use anyhow::{bail, Result};
use dashmap::DashMap;
use mongodb::bson::doc;
use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use teloxide::{prelude::*, types::{ChatPermissions, MessageId}};

pub const KEY: &str = "antiflood_v2";
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Config {
    pub consecutive: usize,
    pub timed_count: usize,
    pub window: i64,
    pub action: String,
    pub duration: i64,
    pub clear: bool,
}
impl Default for Config {
    fn default() -> Self {
        Self { consecutive: 0, timed_count: 0, window: 30, action: "delete".into(), duration: 3600, clear: false }
    }
}
impl Config {
    pub fn enabled(&self) -> bool { self.consecutive >= 2 || self.timed_count >= 2 }
    pub fn validate(&self) -> bool {
        [self.consecutive, self.timed_count].iter().all(|n| *n == 0 || (2..=100).contains(n))
            && (1..=3600).contains(&self.window)
            && ["ban","mute","kick","tban","tmute","delete"].contains(&self.action.as_str())
            && (60..=365*86400).contains(&self.duration)
    }
}
// Invalid stored data fails closed (no new punishment); never silently enable it.
pub fn load(db: &Database, chat: i64) -> Option<Config> {
    let value = db.get_setting(chat, KEY)?;
    serde_json::from_str::<Config>(&value).ok().filter(Config::validate)
}
pub async fn save(db: &Database, chat: i64, config: &Config) -> Result<()> {
    if !config.validate() { bail!("invalid antiflood configuration"); }
    let col = db.collection(collections::MGMT_SETTINGS).ok_or_else(|| anyhow::anyhow!("MongoDB unavailable"))?;
    let value = serde_json::to_string(config)?;
    col.update_one(doc! {"_id":format!("antiflood:{chat}")}, doc! {"$set":{"chat_id":chat,"key":KEY,"value":&value}})
        .upsert(true).await?;
    db.settings_cache.insert((chat, KEY.into()), value);
    STATE.remove(&chat);
    Ok(())
}
/// Strict, non-clamping parser: temporary Telegram restrictions must not become permanent.
pub fn duration(token: &str, min: i64, max: i64) -> Option<i64> {
    let unit = token.chars().last()?;
    let multiplier = match unit { 's'=>1, 'm'=>60, 'h'=>3600, 'd'=>86400, 'w'=>604800, _=>return None };
    let value = token.strip_suffix(unit)?.parse::<i64>().ok()?.checked_mul(multiplier)?;
    (min..=max).contains(&value).then_some(value)
}
#[derive(Default)]
pub struct Tracker { chats: HashMap<i64, Run> }
struct Run {
    config: Config,
    last: u64,
    consecutive: Vec<i32>,
    timed: HashMap<u64, VecDeque<(i64,i32)>>,
    latest_id: i32,
    touched: i64,
}
static STATE: Lazy<DashMap<i64, Tracker>> = Lazy::new(DashMap::new);
/// Exempt or different senders interrupt consecutive runs, but not timer windows.
pub fn interrupt(chat: i64, user: Option<u64>) {
    if let Some(mut tracker) = STATE.get_mut(&chat) {
        if let Some(run) = tracker.chats.get_mut(&chat) {
            if user != Some(run.last) { run.consecutive.clear(); }
        }
    }
}
pub fn observe(chat: i64, user: u64, id: i32, now: i64, config: &Config) -> Option<Vec<i32>> {
    // Bound global chat entries; dropping counters never generates a punishment.
    if STATE.len() >= 4096 && !STATE.contains_key(&chat) {
        STATE.retain(|_, tracker| tracker.chats.values().any(|run| now.saturating_sub(run.touched) < 3600));
        if STATE.len() >= 4096 { return None; }
    }
    STATE.entry(chat).or_default().observe(chat,user,id,now,config)
}
impl Tracker {
    pub fn observe(&mut self, chat: i64, user: u64, id: i32, now: i64, config: &Config) -> Option<Vec<i32>> {
        if !config.validate() || !config.enabled() { self.chats.remove(&chat); return None; }
        let run = self.chats.entry(chat).or_insert_with(|| Run {
            config: config.clone(), last:0, consecutive:Vec::new(), timed:HashMap::new(), latest_id:0, touched:now,
        });
        if run.config != *config {
            *run = Run {config:config.clone(),last:0,consecutive:Vec::new(),timed:HashMap::new(),latest_id:0,touched:now};
        }
        // Ignore duplicate/out-of-order deliveries rather than count a replay twice.
        if id <= run.latest_id || now < run.touched { return None; }
        run.latest_id=id;
        run.touched=now;
        if run.last != user { run.consecutive.clear(); run.last=user; }
        if config.consecutive >= 2 { run.consecutive.push(id); }
        run.timed.retain(|_, entries| {
            while entries.front().is_some_and(|(time,_)| now.saturating_sub(*time) >= config.window) { entries.pop_front(); }
            !entries.is_empty()
        });
        if config.timed_count >= 2 && (run.timed.len() < 1000 || run.timed.contains_key(&user)) {
            run.timed.entry(user).or_default().push_back((now,id));
        }
        let consecutive = config.consecutive >= 2 && run.consecutive.len() >= config.consecutive;
        let timed = config.timed_count >= 2 && run.timed.get(&user).is_some_and(|v| v.len() >= config.timed_count);
        if !consecutive && !timed { return None; }
        let mut ids = run.consecutive.clone();
        if let Some(entries) = run.timed.remove(&user) { ids.extend(entries.into_iter().map(|(_,id)|id)); }
        ids.sort_unstable(); ids.dedup();
        run.consecutive.clear();
        Some(ids)
    }
}

/// No retry on uncertain delivery; kick only unbans after a confirmed ban.
/// Clear deletes only the triggering user's tracked message IDs (at most 199).
pub async fn apply_flood_action(bot: &Bot, chat: ChatId, user: u64, current: i32, ids: &[i32], config: &Config) -> Result<()> {
    if !config.validate() { bail!("invalid antiflood configuration"); }
    let until = chrono::Utc::now() + chrono::Duration::seconds(config.duration);
    let _confirmed = match config.action.as_str() {
        "ban" => bot.ban_chat_member(chat,UserId(user)).await?,
        "tban" => bot.ban_chat_member(chat,UserId(user)).until_date(until).await?,
        "mute" => bot.restrict_chat_member(chat,UserId(user),ChatPermissions::empty()).await?,
        "tmute" => bot.restrict_chat_member(chat,UserId(user),ChatPermissions::empty()).until_date(until).await?,
        "kick" => {
            // Teloxide True rejects false/malformed acknowledgements during decoding.
            bot.ban_chat_member(chat,UserId(user)).await?;
            bot.unban_chat_member(chat,UserId(user)).only_if_banned(true).await?
        }
        "delete" => bot.delete_message(chat,MessageId(current)).await?,
        _ => bail!("invalid antiflood action"),
    };
    if config.clear {
        for id in ids {
            if config.action == "delete" && *id == current { continue; }
            // Cleanup failure must not misreport the separately acknowledged action.
            if bot.delete_message(chat,MessageId(*id)).await.is_err() {
                tracing::warn!("Antiflood cleanup deletion unconfirmed");
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn strict_inputs_and_safe_defaults() {
        assert_eq!(Config::default().action,"delete");
        assert!(!Config::default().enabled());
        assert_eq!(duration("30s",1,3600),Some(30));
        assert_eq!(duration("3d",30,365*86400),Some(259200));
        for s in ["0s","-1s","1é","999999999999999999w","abc"] { assert_eq!(duration(s,1,3600),None); }
        assert_eq!(duration("29s",30,365*86400),None);
        assert_eq!(duration("366d",30,365*86400),None);
    }
    #[test]
    fn consecutive_reset_replay_config_change_and_chat_isolation() {
        let mut t=Tracker::default(); let mut c=Config {consecutive:3,..Config::default()};
        assert!(t.observe(-1,1,1,0,&c).is_none());
        assert!(t.observe(-1,1,1,0,&c).is_none());
        assert!(t.observe(-1,2,2,0,&c).is_none());
        assert!(t.observe(-1,1,3,0,&c).is_none());
        assert!(t.observe(-2,1,4,0,&c).is_none());
        assert!(t.observe(-1,1,4,0,&c).is_none());
        assert_eq!(t.observe(-1,1,5,0,&c),Some(vec![3,4,5]));
        assert!(t.observe(-1,1,6,0,&c).is_none());
        c.action="mute".into();
        assert!(t.observe(-1,1,7,0,&c).is_none());
        assert!(t.observe(-1,1,8,0,&c).is_none());
        assert_eq!(t.observe(-1,1,9,0,&c),Some(vec![7,8,9]));
    }
    #[test]
    fn timer_boundary_other_users_and_cleanup_ids() {
        let mut t=Tracker::default(); let c=Config{timed_count:3,window:30,..Config::default()};
        assert!(t.observe(-1,1,1,0,&c).is_none());
        assert!(t.observe(-1,2,2,1,&c).is_none());
        assert!(t.observe(-1,1,3,29,&c).is_none());
        assert!(t.observe(-1,1,4,30,&c).is_none()); // at boundary ID 1 expires
        assert_eq!(t.observe(-1,1,5,30,&c),Some(vec![3,4,5]));
        assert!(t.observe(-1,1,6,30,&c).is_none());
    }
    #[tokio::test]
    async fn unavailable_database_never_publishes_settings() {
        let db=Database::in_memory();
        assert!(save(&db,-1,&Config::default()).await.is_err());
        assert!(db.get_setting(-1,KEY).is_none());
    }
    #[test]
    fn exemption_interrupts_consecutive_without_erasing_timer() {
        let c=Config{consecutive:3,timed_count:4,..Config::default()};
        assert!(observe(-982311,1,1,0,&c).is_none());
        assert!(observe(-982311,1,2,0,&c).is_none());
        interrupt(-982311,None);
        assert!(observe(-982311,1,3,0,&c).is_none());
        assert_eq!(observe(-982311,1,4,0,&c),Some(vec![1,2,3,4]));
        STATE.remove(&-982311);
    }
    #[tokio::test]
    #[ignore = "requires isolated real MongoDB via GUARDIAN_TEST_MONGO_URI"]
    async fn real_mongo_antiflood_settings_are_scoped_and_durable() {
        let uri=std::env::var("GUARDIAN_TEST_MONGO_URI").unwrap();
        let name=format!("antiflood_test_{}",mongodb::bson::oid::ObjectId::new().to_hex());
        let db=Database::connect(&uri,&name).await.unwrap();
        let config=Config{consecutive:7,action:"tban".into(),duration:259200,..Config::default()};
        save(&db,-1,&config).await.unwrap();
        assert_eq!(load(&db,-1),Some(config.clone()));
        assert!(load(&db,-2).is_none());
        let restarted=Database::connect(&uri,&name).await.unwrap();
        restarted.load_caches().await;
        assert_eq!(load(&restarted,-1),Some(config));
        assert!(load(&restarted,-2).is_none());
        mongodb::Client::with_uri_str(&uri).await.unwrap().database(&name).drop().await.unwrap();
    }

    async fn fixture(reply: &'static str) -> (Bot,tokio::task::JoinHandle<String>) {
        use tokio::io::{AsyncReadExt,AsyncWriteExt};
        let listener=tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address=listener.local_addr().unwrap();
        let task=tokio::spawn(async move {
            let (mut socket,_)=listener.accept().await.unwrap();
            let mut bytes=Vec::new();
            loop {
                let mut chunk=[0u8;4096];
                let n=socket.read(&mut chunk).await.unwrap();
                if n==0 {break;}
                bytes.extend_from_slice(&chunk[..n]);
                if let Some(end)=bytes.windows(4).position(|w|w==b"\r\n\r\n") {
                    let headers=String::from_utf8_lossy(&bytes[..end]);
                    let length=headers.lines().find_map(|line| {
                        let (name,value)=line.split_once(':')?;
                        if name.eq_ignore_ascii_case("content-length") {value.trim().parse::<usize>().ok()} else {None}
                    }).unwrap_or(0);
                    if bytes.len()>=end+4+length {break;}
                }
            }
            let response=format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",reply.len(),reply);
            socket.write_all(response.as_bytes()).await.unwrap();
            String::from_utf8(bytes).unwrap()
        });
        let client=reqwest::Client::builder().no_proxy().timeout(std::time::Duration::from_secs(2)).build().unwrap();
        let bot=Bot::with_client("test",client).set_api_url(format!("http://{address}").parse().unwrap());
        (bot,task)
    }
    #[tokio::test]
    async fn temporary_action_carries_expiry_and_failed_kick_does_not_unban() {
        let (bot,request)=fixture(r#"{"ok":true,"result":true}"#).await;
        let config=Config{action:"tmute".into(),duration:259200,..Config::default()};
        apply_flood_action(&bot,ChatId(-1),7,5,&[5],&config).await.unwrap();
        let wire=request.await.unwrap();
        assert!(wire.to_ascii_lowercase().contains("restrictchatmember"));
        assert!(wire.contains("until_date"));
        let (bot,request)=fixture(r#"{"ok":true,"result":false}"#).await;
        let config=Config{action:"kick".into(),..Config::default()};
        assert!(apply_flood_action(&bot,ChatId(-1),7,5,&[5],&config).await.is_err());
        assert!(request.await.unwrap().to_ascii_lowercase().contains("banchatmember"));
    }

}
