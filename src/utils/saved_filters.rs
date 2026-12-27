//! Scoped Telegram source copies and requester-bound destructive confirmations.
use crate::{core::AppState, utils::rich_msg::{pbtn, BtnStyle}};
use anyhow::{bail, Result};
use dashmap::DashMap;
use once_cell::sync::Lazy;
use serde::{Deserialize,Serialize};
use serde_json::Value;
use std::{sync::Arc,time::{Duration,Instant}};
use teloxide::{prelude::*};
const PREFIX: &str = "\u{1e}CHISA_FILTER_COPY_V1:";
#[derive(Serialize,Deserialize)]
struct Source { chat: i64, message: i32, keyboard: Option<Value> }
pub fn capture(reply: &Message, target: i64) -> Result<String> {
    if reply.chat.id.0!=target {bail!("Save source must be in the target group, not a connected private chat");}
    let wire=serde_json::to_value(reply)?;
    if wire.get("has_protected_content").and_then(Value::as_bool)==Some(true) {bail!("Protected messages cannot be saved as copies");}
    let keyboard=wire.get("reply_markup").cloned();
    if let Some(keyboard)=&keyboard {
        let rows=keyboard.get("inline_keyboard").and_then(Value::as_array).ok_or_else(||anyhow::anyhow!("Unsupported keyboard"))?;
        for row in rows {
            for button in row.as_array().ok_or_else(||anyhow::anyhow!("Invalid keyboard row"))? {
                if !button.get("url").and_then(Value::as_str).is_some_and(|url|url.starts_with("https://")||url.starts_with("http://")||url.starts_with("tg://")) {
                    bail!("Only URL buttons can be saved; callback/payment/login actions cannot be replayed safely");
                }
            }
        }
    }
    Ok(format!("{PREFIX}{}",serde_json::to_string(&Source{chat:target,message:reply.id.0,keyboard})?))
}
/// copyMessage preserves supported text entities/custom emoji/media on Telegram.
/// Source deletion/protection/unsupported rich-message types can make copying fail.
pub async fn send(state: &AppState, msg: &Message, stored: &str) -> Result<()> {
    if let Some(encoded)=stored.strip_prefix(PREFIX) {
        let source: Source=serde_json::from_str(encoded)?;
        if source.chat!=msg.chat.id.0 || source.message<=0 {bail!("Filter source scope mismatch");}
        state.tg_rich.copy_filter_message(source.chat,source.message,msg.id.0,source.keyboard.as_ref()).await?;
    } else {
        // Preserve legacy plain text semantics: do not reinterpret stored HTML.
        state.tg_rich.send_message(msg.chat.id.0,stored,None,Some(msg.id.0),false).await?;
    }
    Ok(())
}
/// Named template substitutions scan only the template, never inserted user text.
pub fn fill_named(template: &str, values: &[(&str,String)]) -> String {
    let mut out=String::with_capacity(template.len());let mut rest=template;
    while let Some(open)=rest.find('{') {
        out.push_str(&rest[..open]);rest=&rest[open..];
        let Some(close)=rest.find('}') else {break;};
        let name=&rest[1..close];
        match values.iter().find(|(key,_)|*key==name) {
            Some((_,value))=>out.push_str(value),None=>out.push_str(&rest[..=close]),
        }
        rest=&rest[close+1..];
    }
    out.push_str(rest);out
}
struct Pending {
    requester:u64, origin:i64, message:i32, target:i64, expires:Instant,
    snapshot:Vec<(String,String)>,
}
impl Pending {
    fn allows(&self, user:u64, chat:i64, message:i32, now:Instant)->bool {
        self.requester==user && self.origin==chat && self.message==message && now<self.expires
    }
}
static PENDING:Lazy<DashMap<String,Pending>>=Lazy::new(DashMap::new);
pub async fn request_clear(state:&AppState,msg:&Message,target:i64,requester:u64)->Result<()> {
    PENDING.retain(|_,pending|pending.expires>Instant::now());
    if PENDING.len()>=1024 {bail!("Confirmation capacity reached; try later");}
    let snapshot:Vec<_>=state.db.filters_cache.iter().filter(|entry|entry.key().0==target)
        .map(|entry|(entry.key().1.clone(),entry.value().clone())).collect();
    if snapshot.len()>1000 {bail!("Too many filters for one confirmation; remove individually first");}
    let token=format!("{:032x}",rand::random::<u128>());
    let keyboard=vec![vec![pbtn("Delete saved filters",format!("filterclear:{token}"),Some(BtnStyle::Danger),Some("TRASH_DELETE")),
        pbtn("Cancel",format!("filtercancel:{token}"),Some(BtnStyle::Primary),Some("CLOSE"))]];
    let id=state.tg_rich.send_message(msg.chat.id.0,
        &format!("Delete up to <b>{}</b> filters from the selected group? Only this snapshot is eligible. Confirmation expires in 2 minutes.",snapshot.len()),Some(&keyboard),Some(msg.id.0),true).await?;
    PENDING.insert(token,Pending{requester,origin:msg.chat.id.0,message:id,target,expires:Instant::now()+Duration::from_secs(120),snapshot});
    Ok(())
}
pub async fn callback(bot:&Bot,q:&CallbackQuery,state:&Arc<AppState>,data:&str)->bool {
    let (cancel,token)=if let Some(token)=data.strip_prefix("filterclear:"){(false,token)}
        else if let Some(token)=data.strip_prefix("filtercancel:"){(true,token)} else{return false;};
    let Some(message)=q.regular_message() else {return true;};
    let target=PENDING.get(token).filter(|pending|pending.allows(q.from.id.0,message.chat.id.0,message.id.0,Instant::now())).map(|pending|pending.target);
    let Some(target)=target else {
        let _=state.tg_rich.answer_callback(&q.id.0,Some("Expired or not your confirmation."),true).await;return true;
    };
    if !state.can_moderate(bot,target,q.from.id.0).await {
        let _=state.tg_rich.answer_callback(&q.id.0,Some("Current group moderator permission required."),true).await;return true;
    }
    let Some((_,pending))=PENDING.remove_if(token,|_,pending|pending.allows(q.from.id.0,message.chat.id.0,message.id.0,Instant::now())) else {return true;};
    let text=if cancel {"Cancelled. No filters deleted.".into()} else {
        match state.db.delete_filter_snapshot(target,&pending.snapshot).await {
            Ok(count)=>format!("Deleted {count} matching filters. New or changed filter contents were retained."),
            Err(_)=>"Deletion not fully confirmed; some filters may have been removed. Inspect /filters before retrying.".into(),
        }
    };
    let _=state.tg_rich.edit_message(message.chat.id.0,message.id.0,&text,Some(&vec![]),None).await;
    let _=state.tg_rich.answer_callback(&q.id.0,None,false).await;
    true
}
#[cfg(test)]
mod tests {
    use super::*;
    fn message(extra:Value)->Message {
        let mut wire=serde_json::json!({"message_id":42,"date":1700000000,"text":"hello","chat":{"id":-1,"type":"supergroup","title":"Test"}});
        for (key,value) in extra.as_object().unwrap(){wire[key]=value.clone();}
        serde_json::from_value(wire).unwrap()
    }
    #[test]
    fn capture_rejects_cross_chat_protected_and_action_buttons() {
        let source=message(serde_json::json!({}));
        let encoded=capture(&source,-1).unwrap();
        let decoded:Source=serde_json::from_str(encoded.strip_prefix(PREFIX).unwrap()).unwrap();
        assert_eq!((decoded.chat,decoded.message),(-1,42));
        assert!(capture(&source,-2).is_err());
        assert!(capture(&message(serde_json::json!({"has_protected_content":true})),-1).is_err());
        let url=message(serde_json::json!({"reply_markup":{"inline_keyboard":[[{"text":"Site","url":"https://example.com"}]]}}));
        assert!(capture(&url,-1).is_ok());
        let action=message(serde_json::json!({"reply_markup":{"inline_keyboard":[[{"text":"Admin action","callback_data":"promote:7"}]]}}));
        assert!(capture(&action,-1).is_err());
    }
    #[test]
    fn named_values_are_literal_and_unknown_tokens_survive() {
        assert_eq!(fill_named("{first} {last} {missing}",&[("first","A {last}".into()),("last","B".into())]),"A {last} B {missing}");
    }
    #[test]
    fn confirmation_requires_owner_chat_message_and_fresh_time() {
        let now=Instant::now();let pending=Pending{requester:7,origin:-1,message:42,target:-2,expires:now+Duration::from_secs(120),snapshot:vec![]};
        assert!(pending.allows(7,-1,42,now));
        for (user,chat,msg) in [(8,-1,42),(7,-2,42),(7,-1,43)] {assert!(!pending.allows(user,chat,msg,now));}
        assert!(!pending.allows(7,-1,42,now+Duration::from_secs(120)));
    }
}
