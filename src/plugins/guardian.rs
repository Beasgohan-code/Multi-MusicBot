//! Opt-in delayed deletion. One active bot consumer per token is required.
//! Mongo-backed jobs use at-most-once claims: unknown delivery is never retried.
use crate::core::AppState;
use mongodb::bson::{doc, Bson, Document};
use once_cell::sync::Lazy;
use std::sync::Arc;
use teloxide::{prelude::*, types::{ChatId, MessageId, UserId}};
use tokio::sync::Mutex;
use tokio_util::sync::CancellationToken;

const SETTINGS: &str = "guardian_settings";
const JOBS: &str = "guardian_jobs";
static LOCKS: Lazy<Vec<Mutex<()>>> = Lazy::new(|| (0..256).map(|_| Mutex::new(())).collect());
fn lock(chat: i64) -> &'static Mutex<()> { &LOCKS[(chat.unsigned_abs() % 256) as usize] }
fn now() -> i64 { chrono::Utc::now().timestamp() }
fn bot_id(state: &AppState) -> i64 {
    state.bot_info.read().map(|info| info.id as i64).unwrap_or(0)
}
fn settings_id(bot_id: i64, chat: i64) -> String { format!("{bot_id}:{chat}") }
fn number(doc: &Document, key: &str) -> i64 { doc.get_i64(key).unwrap_or(0) }
fn permitted(settings: &Document, user: i64) -> bool {
    settings.get_array("permits").map(|list| list.contains(&Bson::Int64(user))).unwrap_or(false)
}
fn active(settings: &Document, revision: i64, user: i64) -> bool {
    settings.get_bool("enabled").unwrap_or(false)
        && number(settings, "revision") == revision && !permitted(settings, user)
}
/// Explicit units; no bare numbers, negatives, decimals or overflow.
fn delay(value: &str) -> Option<i64> {
    if value == "off" { return Some(0); }
    let unit = value.chars().last()?;
    let digits = &value[..value.len()-unit.len_utf8()];
    if !digits.bytes().all(|b| b.is_ascii_digit()) { return None; }
    let multiplier = match unit { 's' => 1, 'm' => 60, 'h' => 3600, _ => return None };
    let seconds = digits.parse::<i64>().ok()?.checked_mul(multiplier)?;
    (60..=21600).contains(&seconds).then_some(seconds)
}
async fn settings(state: &AppState, chat: i64) -> anyhow::Result<Document> {
    let collection = state.db.collection(SETTINGS).ok_or_else(|| anyhow::anyhow!("Guardian storage unavailable"))?;
    Ok(collection.find_one(doc!{"_id": settings_id(bot_id(state),chat)}).await?.unwrap_or_default())
}
fn command(msg: &Message, username: &str) -> Option<(String,String)> {
    let text = msg.text()?.trim();
    if !text.starts_with('/') && !text.starts_with('.') { return None; }
    let mut parts = text[1..].splitn(2,char::is_whitespace);
    let mut name = parts.next()?.splitn(2,'@');
    let cmd = name.next()?.to_ascii_lowercase();
    if let Some(mention) = name.next() {
        if !mention.eq_ignore_ascii_case(username) { return None; }
    }
    if !matches!(cmd.as_str(), "setdelay"|"editdelay"|"mediadelay"|"permit"|"unpermit"|"permitlist"|"guard") { return None; }
    Some((cmd,parts.next().unwrap_or("").trim().to_ascii_lowercase()))
}
fn authority(owner: bool, attributable: bool, can_restrict_members: bool, can_promote_members: bool) -> bool {
    attributable && (owner || (can_restrict_members && can_promote_members))
}
async fn authorized(bot: &Bot, state: &AppState, msg: &Message) -> bool {
    if msg.sender_chat.is_some() { return false; }
    let Some(user) = &msg.from else { return false; };
    if state.config.is_owner(user.id.0) { return true; }
    match bot.get_chat_member(msg.chat.id,user.id).await {
        Ok(member) => authority(false,true,member.kind.can_restrict_members(),member.kind.can_promote_members()),
        Err(_) => false,
    }
}
async fn reply(state: &AppState, msg: &Message, body: &str) {
    let text = format!("🛡️ <b>Guardian</b>\n\n{body}");
    let _ = state.tg_rich.send_message(msg.chat.id.0,&text,None,Some(msg.id.0),true).await;
}
async fn configure(state: &AppState, msg: &Message, cmd: &str, arg: &str) -> anyhow::Result<String> {
    let chat = msg.chat.id.0;
    let collection = state.db.collection(SETTINGS).ok_or_else(|| anyhow::anyhow!("storage unavailable"))?;
    let current = settings(state,chat).await?;
    let mut update = doc!{};
    match cmd {
        "setdelay"|"editdelay"|"mediadelay" => {
            let Some(seconds) = delay(arg) else { return Ok("Use 1m–6h (for example 5m), or off. /setdelay sets both timers; /editdelay disables the media timer; /mediadelay disables the edit timer.".into()); };
            update.insert("$set",doc!{"edit_delay":if cmd=="mediadelay" {0_i64} else {seconds}, "media_delay":if cmd=="editdelay" {0_i64} else {seconds}});
        }
        "guard" => {
            if !matches!(arg,"on"|"off") { return Ok("Usage: /guard on or /guard off. Configure timers separately.".into()); }
            update.insert("$set",doc!{"enabled":arg=="on"});
        }
        "permit"|"unpermit" => {
            if !arg.is_empty() { return Ok("Reply to a user's message without extra arguments.".into()); }
            let Some(target) = msg.reply_to_message().filter(|m| m.sender_chat.is_none()).and_then(|m| m.from.as_ref()) else {
                return Ok("Reply to an identifiable user's message; anonymous/channel senders cannot be permitted.".into());
            };
            let user = i64::try_from(target.id.0)?;
            if cmd=="permit" {
                if current.get_array("permits").map(|v|v.len()>=100).unwrap_or(false) && !permitted(&current,user) {
                    return Ok("Permit list is limited to 100 users per chat. Remove a permit first.".into());
                }
                update.insert("$addToSet",doc!{"permits":user});
            } else { update.insert("$pull",doc!{"permits":user}); }
        }
        "permitlist" => {
            if !arg.is_empty() { return Ok("Usage: /permitlist".into()); }
            let ids: Vec<String> = current.get_array("permits").map(|list|list.iter().filter_map(|id| id.as_i64()).map(|id|format!("<code>{id}</code>")).collect()).unwrap_or_default();
            return Ok(if ids.is_empty() {"No permitted users in this chat.".into()} else {format!("Permitted user IDs:\n{}",ids.join("\n"))});
        }
        _ => return Ok("Unknown Guardian command.".into()),
    }
    // Every change invalidates earlier jobs, including off/on and permit changes.
    update.insert("$inc",doc!{"revision":1_i64});
    collection.update_one(doc!{"_id":settings_id(bot_id(state),chat)},update).upsert(true).await?;
    let saved = settings(state,chat).await?;
    Ok(format!("Saved. Guardian: <b>{}</b>\nEdit delay: {}s · Media delay: {}s\nEarlier pending jobs are cancelled by this configuration change. Bot needs Delete messages rights. Other moderation rules remain independent.",if saved.get_bool("enabled").unwrap_or(false) {"on"} else {"off"},number(&saved,"edit_delay"),number(&saved,"media_delay")))
}
fn media(msg: &Message) -> bool {
    msg.photo().is_some() || msg.video().is_some() || msg.voice().is_some()
        || msg.audio().is_some() || msg.document().is_some()
}
async fn schedule(bot: &Bot, state: &AppState, msg: &Message, edited: bool) -> anyhow::Result<()> {
    if !(msg.chat.is_group() || msg.chat.is_supergroup()) || msg.sender_chat.is_some() { return Ok(()); }
    let Some(sender) = &msg.from else { return Ok(()); };
    if sender.id.0 == bot_id(state) as u64 { return Ok(()); }
    if !edited && !media(msg) { return Ok(()); }
    let _guard = lock(msg.chat.id.0).lock().await;
    let config = settings(state,msg.chat.id.0).await?;
    let user = i64::try_from(sender.id.0)?;
    if !active(&config,number(&config,"revision"),user) { return Ok(()); }
    let seconds = number(&config,if edited {"edit_delay"} else {"media_delay"});
    if !(60..=21600).contains(&seconds) { return Ok(()); }
    // Fresh server-side rights check, not a stale admin-cache decision.
    if !bot.get_chat_member(msg.chat.id,UserId(bot_id(state) as u64)).await?.kind.can_delete_messages() { return Ok(()); }
    let collection = state.db.collection(JOBS).ok_or_else(|| anyhow::anyhow!("storage unavailable"))?;
    let kind = if edited {"edit"} else {"media"};
    let id = format!("{}:{}:{}:{kind}:{}",bot_id(state),msg.chat.id.0,msg.id.0,number(&config,"revision"));
    // Duplicate updates/edits never extend the first observed deadline.
    collection.update_one(doc!{"_id":id},doc!{"$setOnInsert":{
        "bot_id":bot_id(state),"chat_id":msg.chat.id.0,"message_id":msg.id.0,
        "user_id":user,"kind":kind,"revision":number(&config,"revision"),
        "due_at":now()+seconds,"status":"pending"
    }}).upsert(true).await?;
    Ok(())
}
/// Return true only for a Guardian command consumed here.
pub async fn on_message(bot: &Bot, state: &AppState, msg: &Message) -> bool {
    if let Some((cmd,arg)) = command(msg,&state.bot_username()) {
        if !(msg.chat.is_group() || msg.chat.is_supergroup()) {
            reply(state,msg,"Guardian commands are group-only.").await;
        } else {
            let _guard = lock(msg.chat.id.0).lock().await;
            if !authorized(bot,state,msg).await {
                reply(state,msg,"Only the bot owner, chat owner, or admins with BOTH Ban users and Add admins rights can use Guardian commands. Anonymous senders are not accepted.").await;
                return true;
            }
            let result = configure(state,msg,&cmd,&arg).await;
            match result {
                Ok(text) => reply(state,msg,&text).await,
                Err(_) => reply(state,msg,"Storage operation not confirmed. No success is reported; check Guardian configuration before retrying.").await,
            }
        }
        return true;
    }
    if schedule(bot,state,msg,false).await.is_err() { tracing::warn!("Guardian media scheduling failed; no deletion attempted"); }
    false
}
pub async fn on_edit(bot: &Bot, state: &AppState, msg: &Message) {
    if schedule(bot,state,msg,true).await.is_err() { tracing::warn!("Guardian edit scheduling failed; no deletion attempted"); }
}
async fn claim_job(jobs: &mongodb::Collection<Document>, bot_id: i64) -> anyhow::Result<Option<Document>> {
    Ok(jobs.find_one_and_update(doc!{"bot_id":bot_id,"status":"pending","due_at":{"$lte":now()}},
        doc!{"$set":{"status":"claimed","claimed_at":now()}}).await?)
}
async fn process_due(bot: &Bot, state: &AppState) -> anyhow::Result<()> {
    let jobs = state.db.collection(JOBS).ok_or_else(|| anyhow::anyhow!("storage unavailable"))?;
    for _ in 0..20 {
        let Some(job) = claim_job(&jobs,bot_id(state)).await? else {break;};
        let id = job.get_str("_id")?.to_string();
        let chat = job.get_i64("chat_id")?;
        let _guard = lock(chat).lock().await;
        let config = settings(state,chat).await?;
        if !active(&config,job.get_i64("revision")?,job.get_i64("user_id")?) {
            jobs.delete_one(doc!{"_id":&id}).await?;
            continue;
        }
        let kind = job.get_str("kind")?;
        let timer = number(&config,if kind=="edit" {"edit_delay"} else {"media_delay"});
        let rights = bot.get_chat_member(ChatId(chat),UserId(bot_id(state) as u64)).await;
        let can_delete_messages = rights.map(|member|member.kind.can_delete_messages()).unwrap_or(false);
        if timer==0 || !can_delete_messages {
            jobs.update_one(doc!{"_id":&id},doc!{"$set":{"status":"cancelled"}}).await?;
            continue;
        }
        let message_id = job.get_i32("message_id")?;
        match bot.delete_message(ChatId(chat),MessageId(message_id)).await {
            Ok(_) => { jobs.delete_many(doc!{"bot_id":bot_id(state),"chat_id":chat,"message_id":message_id}).await?; }
            Err(_) => {
                jobs.update_one(doc!{"_id":&id},doc!{"$set":{"status":"failed_or_unknown"}}).await?;
                tracing::warn!("Guardian deletion not confirmed; job will not be retried automatically");
            }
        }
    }
    Ok(())
}
pub async fn worker(bot: Bot, state: Arc<AppState>, stop: CancellationToken) {
    if let Some(jobs) = state.db.collection(JOBS) {
        let index = mongodb::IndexModel::builder().keys(doc!{"bot_id":1,"status":1,"due_at":1}).build();
        tokio::select! { biased;
            _ = stop.cancelled() => return,
            result = jobs.create_index(index) => {
                if result.is_err() { tracing::warn!("Guardian due-job index unavailable"); }
            }
        }
    }
    loop {
        tokio::select! { biased;
            _ = stop.cancelled() => return,
            result = process_due(&bot,&state) => {
                if result.is_err() { tracing::warn!("Guardian job pass failed; no cleanup success claimed"); }
            }
        }
        tokio::select! { biased;
            _ = stop.cancelled() => return,
            _ = tokio::time::sleep(std::time::Duration::from_secs(2)) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn message(text: &str) -> Message {
        serde_json::from_value(serde_json::json!({
            "message_id":7,"date":1700000000,
            "chat":{"id":-1001,"type":"supergroup","title":"Test"},
            "from":{"id":42,"is_bot":false,"first_name":"Tester"},"text":text
        })).unwrap()
    }
    #[test]
    fn command_prefix_mention_and_argument_validation() {
        for text in ["/setdelay 5m", ".setdelay 5m", "/setdelay@MyBot 5m"] {
            assert_eq!(command(&message(text),"mybot"),Some(("setdelay".into(),"5m".into())));
        }
        for text in ["/setdelay@OtherBot 5m","hello /guard on","!guard on","/play test","."] {
            assert!(command(&message(text),"mybot").is_none(),"{text}");
        }
    }
    #[test]
    fn all_requested_media_types_are_detected_without_plain_text() {
        assert!(!media(&message("normal message")));
        for (kind, payload) in [
            ("photo",serde_json::json!([{"file_id":"p","file_unique_id":"u","width":10,"height":10}])),
            ("video",serde_json::json!({"file_id":"v","file_unique_id":"u","duration":1,"width":10,"height":10,"mime_type":"video/mp4"})),
            ("voice",serde_json::json!({"file_id":"v","file_unique_id":"u","duration":1,"mime_type":"audio/ogg"})),
            ("audio",serde_json::json!({"file_id":"a","file_unique_id":"u","duration":1,"mime_type":"audio/mpeg"})),
            ("document",serde_json::json!({"file_id":"d","file_unique_id":"u","mime_type":"application/pdf"})),
        ] {
            // Build a Bot API wire update, not a mutated serialization of
            // another media variant (which can retain variant-specific fields).
            let mut value = serde_json::json!({
                "message_id":7,"date":1700000000,
                "chat":{"id":-1001,"type":"supergroup","title":"Test"},
                "from":{"id":42,"is_bot":false,"first_name":"Tester"}
            });
            value[kind] = payload;
            let msg: Message = serde_json::from_value(value.clone()).unwrap();
            assert!(media(&msg),"{kind}: {msg:?}; wire={value}");
        }
    }
    #[test]
    fn authorization_requires_both_rights_and_no_anonymous_sender() {
        assert!(authority(true,true,false,false));
        assert!(authority(false,true,true,true));
        assert!(!authority(false,true,true,false));
        assert!(!authority(false,true,false,true));
        assert!(!authority(false,true,false,false));
        assert!(!authority(true,false,true,true));
    }
    #[tokio::test]
    #[ignore = "requires isolated real MongoDB via GUARDIAN_TEST_MONGO_URI; never mocked"]
    async fn real_mongo_atomic_claim_is_scoped_and_durable() {
        let uri = std::env::var("GUARDIAN_TEST_MONGO_URI").expect("set isolated Mongo URI");
        let client = mongodb::Client::with_uri_str(&uri).await.unwrap();
        let name = format!("guardian_test_{}",mongodb::bson::oid::ObjectId::new().to_hex());
        let db = client.database(&name);
        let jobs = db.collection::<Document>(JOBS);
        jobs.insert_many([
            doc!{"_id":"one","bot_id":1_i64,"status":"pending","due_at":now()-1},
            doc!{"_id":"other","bot_id":2_i64,"status":"pending","due_at":now()-1},
            doc!{"_id":"later","bot_id":1_i64,"status":"pending","due_at":now()+3600},
        ]).await.unwrap();
        let (first,second) = tokio::join!(claim_job(&jobs,1),claim_job(&jobs,1));
        assert_eq!(usize::from(first.unwrap().is_some())+usize::from(second.unwrap().is_some()),1);
        // A recreated collection handle models worker restart: claimed jobs are
        // not reclaimed, and another bot's pending job remains untouched.
        let recovered = client.database(&name).collection::<Document>(JOBS);
        assert!(claim_job(&recovered,1).await.unwrap().is_none());
        assert!(claim_job(&recovered,2).await.unwrap().is_some());
        db.drop().await.unwrap();
    }
    #[test]
    fn timers_validate_boundaries_and_overflow() {
        for (value,expected) in [("off",Some(0)),("1m",Some(60)),("60s",Some(60)),("6h",Some(21600)),("5m",Some(300)),("59s",None),("7h",None),("0m",None),("-1m",None),("1.5m",None),("5",None),("999999999999999999999h",None),("",None),("😭",None),("5😭",None)] {
            assert_eq!(delay(value),expected,"{value}");
        }
    }
    #[test]
    fn settings_scope_revision_and_permit_fail_closed() {
        assert_ne!(settings_id(1,-1),settings_id(2,-1));
        assert_ne!(settings_id(1,-1),settings_id(1,-2));
        assert!(!active(&doc!{},0,10));
        let config = doc!{"enabled":true,"revision":2_i64,"permits":[10_i64]};
        assert!(!active(&config,2,10));
        assert!(!active(&config,1,11));
        assert!(active(&config,2,11));
        assert!(!active(&doc!{"enabled":false,"revision":2_i64},2,11));
    }
}
