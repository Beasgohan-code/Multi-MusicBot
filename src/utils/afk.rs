//! Ephemeral AFK status and same-chat media reuse, never a durable media store.
use teloxide::{prelude::*,types::{ChatId, FileId, InputFile, MessageId, ParseMode, ReplyParameters}};
use crate::utils::rich_msg::truncate_html;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MediaKind { Photo, Video, Animation, Sticker, Audio, Voice, Document }
#[derive(Clone, Debug)]
pub struct Attachment { pub chat: i64, pub kind: MediaKind, pub file: FileId }
#[derive(Clone, Debug)]
pub struct Status { pub reason: String, pub since: i64, pub name: String, pub media: Option<Attachment> }
impl Status {
    pub fn from_message(msg: &Message, reason: &str) -> Self {
        Self {reason:reason.trim().chars().take(300).collect(),since:chrono::Utc::now().timestamp(),
            name:msg.from.as_ref().map(|user|user.full_name()).unwrap_or_default(),
            media:msg.reply_to_message().filter(|reply|reply.chat.id==msg.chat.id).and_then(attachment)}
    }
    pub fn media_for(&self, chat: i64) -> Option<Attachment> {
        self.media.as_ref().filter(|media|media.chat==chat).cloned()
    }
}
/// Exact standalone words only: not 'office', 'brb123', or '/off'.
pub fn bare_reason(text: &str) -> Option<String> {
    let mut words=text.trim().splitn(2,char::is_whitespace);
    match words.next()?.to_ascii_lowercase().as_str() {
        "brb" | "off" => Some(words.next().unwrap_or("").trim().chars().take(300).collect()),
        _ => None,
    }
}
fn attachment(msg: &Message) -> Option<Attachment> {
    // Never re-post protected content. Fail closed if inspection is unavailable.
    let wire=serde_json::to_value(msg).ok()?;
    if wire.get("has_protected_content").and_then(serde_json::Value::as_bool)==Some(true) {return None;}
    let (kind,file)=if let Some(v)=msg.animation() {(MediaKind::Animation,v.file.id.clone())}
        else if let Some(v)=msg.photo().and_then(|items|items.last()) {(MediaKind::Photo,v.file.id.clone())}
        else if let Some(v)=msg.video() {(MediaKind::Video,v.file.id.clone())}
        else if let Some(v)=msg.sticker() {(MediaKind::Sticker,v.file.id.clone())}
        else if let Some(v)=msg.audio() {(MediaKind::Audio,v.file.id.clone())}
        else if let Some(v)=msg.voice() {(MediaKind::Voice,v.file.id.clone())}
        else if let Some(v)=msg.document() {(MediaKind::Document,v.file.id.clone())}
        else {return None;};
    Some(Attachment{chat:msg.chat.id.0,kind,file})
}
async fn send_attachment(bot: &Bot, chat: ChatId, reply: MessageId, media: Attachment) -> ResponseResult<Message> {
    let file=InputFile::file_id(media.file);
    let response=ReplyParameters::new(reply);
    match media.kind {
        MediaKind::Photo => bot.send_photo(chat,file).reply_parameters(response).await,
        MediaKind::Video => bot.send_video(chat,file).reply_parameters(response).await,
        MediaKind::Animation => bot.send_animation(chat,file).reply_parameters(response).await,
        MediaKind::Sticker => bot.send_sticker(chat,file).reply_parameters(response).await,
        MediaKind::Audio => bot.send_audio(chat,file).reply_parameters(response).await,
        MediaKind::Voice => bot.send_voice(chat,file).reply_parameters(response).await,
        MediaKind::Document => bot.send_document(chat,file).reply_parameters(response).await,
    }
}
/// Only acknowledged messages are scheduled. No delivery retry on ambiguity.
/// Cleanup is best-effort, process-local, and cannot survive a service restart.
pub async fn send_notification(bot: &Bot, msg: &Message, html: &str, media: Vec<Attachment>) {
    let sent=match bot.send_message(msg.chat.id,truncate_html(html,4096)).parse_mode(ParseMode::Html)
        .reply_parameters(ReplyParameters::new(msg.id)).await {
        Ok(sent) if sent.id.0>0 => sent,
        _ => {tracing::warn!("AFK notice unconfirmed; no retry");return;}
    };
    schedule_cleanup(bot,msg.chat.id,sent.id);
    for attachment in media.into_iter().filter(|media|media.chat==msg.chat.id.0).take(5) {
        match send_attachment(bot,msg.chat.id,sent.id,attachment).await {
            Ok(sent) if sent.id.0>0 => schedule_cleanup(bot,msg.chat.id,sent.id),
            _ => tracing::warn!("AFK attachment unconfirmed; no retry"),
        }
    }
}
fn schedule_cleanup(bot: &Bot, chat: ChatId, id: MessageId) {
    let bot=bot.clone();
    tokio::spawn(cleanup_after(async move {
        if bot.delete_message(chat,id).await.is_err() {tracing::warn!("AFK notice cleanup unconfirmed");}
    }));
}

async fn cleanup_after(cleanup: impl std::future::Future<Output=()>) {
    tokio::time::sleep(std::time::Duration::from_secs(180)).await;
    cleanup.await;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test(start_paused = true)]
    async fn notification_cleanup_waits_three_minutes_not_before() {
        let (tx,mut rx)=tokio::sync::mpsc::channel(1);
        let task=tokio::spawn(cleanup_after(async move {tx.send(42).await.unwrap();}));
        tokio::task::yield_now().await;
        tokio::time::advance(std::time::Duration::from_secs(179)).await;
        tokio::task::yield_now().await;
        assert!(rx.try_recv().is_err());
        tokio::time::advance(std::time::Duration::from_secs(1)).await;
        assert_eq!(rx.recv().await,Some(42));
        task.await.unwrap();
    }

    #[test]
    fn bare_triggers_are_exact_unicode_safe_and_bounded() {
        assert_eq!(bare_reason("off lunch"),Some("lunch".into()));
        assert_eq!(bare_reason(" BRB\n仕事 "),Some("仕事".into()));
        assert_eq!(bare_reason("off"),Some(String::new()));
        for text in ["office","offline now","brb123","/off","afk"] {assert_eq!(bare_reason(text),None);}
        assert_eq!(bare_reason(&format!("brb {}","語".repeat(301))).unwrap().chars().count(),300);
    }
    fn message(extra: serde_json::Value) -> Message {
        let mut wire=serde_json::json!({"message_id":1,"date":1700000000,
            "chat":{"id":-1,"type":"supergroup","title":"Test"},
            "from":{"id":7,"is_bot":false,"first_name":"Name"}});
        for (key,value) in extra.as_object().unwrap() {wire[key]=value.clone();}
        serde_json::from_value(wire).unwrap()
    }
    #[test]
    fn attachment_kinds_protection_and_chat_scope() {
        let common=serde_json::json!({"file_id":"file","file_unique_id":"unique"});
        for (key,kind,details) in [
            ("video",MediaKind::Video,serde_json::json!({"width":10,"height":10,"duration":1})),
            ("animation",MediaKind::Animation,serde_json::json!({"width":10,"height":10,"duration":1})),
            ("audio",MediaKind::Audio,serde_json::json!({"duration":1})),
            ("voice",MediaKind::Voice,serde_json::json!({"duration":1})),
            ("document",MediaKind::Document,serde_json::json!({})),
            ("sticker",MediaKind::Sticker,serde_json::json!({"type":"regular","width":10,"height":10,"is_animated":false,"is_video":false})),
        ] {
            let mut data=common.clone();for (k,v) in details.as_object().unwrap() {data[k]=v.clone();}
            let mut fields=serde_json::Map::new();fields.insert(key.into(),data);
            let reply=message(serde_json::Value::Object(fields));
            let media=attachment(&reply).unwrap();assert_eq!(media.kind,kind);
            let status=Status{reason:String::new(),since:0,name:"Name".into(),media:Some(media)};
            assert!(status.media_for(-1).is_some());assert!(status.media_for(-2).is_none());
        }
        let photo=message(serde_json::json!({"photo":[{"file_id":"photo","file_unique_id":"id","width":10,"height":10}]}));
        assert_eq!(attachment(&photo).unwrap().kind,MediaKind::Photo);
        let protected=message(serde_json::json!({"has_protected_content":true,"photo":[{"file_id":"private","file_unique_id":"id","width":10,"height":10}]}));
        assert!(attachment(&protected).is_none());
        assert!(attachment(&message(serde_json::json!({"text":"only text"}))).is_none());
    }
}
