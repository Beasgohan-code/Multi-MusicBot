//! Minimal owner-enabled Telegram activity cards, never raw console logs/queries.
use crate::core::AppState;
use crate::utils::ui_cards::{status_card, expandable_status_card, native_table_card};
use crate::utils::premium_emoji::{premium_enabled, pe, escape_html};
use std::sync::Arc;
use once_cell::sync::Lazy;
use std::time::Duration;

#[derive(Clone)]
pub enum ActivityEvent {
    Authenticated,
    Stopping { started_unix: i64, stopped_unix: i64 },
    Enabled,
    NewStart {chat_id:i64,user:UserDetails},
    NewUser {chat_id:i64,user:UserDetails},
    NewGroup {chat_id:i64,title:String},
    GroupMembership {chat_id:i64,title:String,added:bool},
    PlaybackAccepted {chat_id:i64,title:String,track_id:String,duration:u64,requester:u64},
    PlaybackFailed {chat_id:i64},
    VoiceReleased {chat_id:i64},
    VoiceAccepted {chat_id:i64,action:&'static str},

    QueueAccepted { chat_id: i64, position: usize, details:SongDetails },
}

#[derive(Clone)]
pub struct UserDetails {pub id:u64,pub name:String,pub username:Option<String>}
impl UserDetails {
    pub fn from_user(user:&teloxide::types::User)->Self {
        Self{id:user.id.0,name:user.full_name(),username:user.username.clone()}
    }
}
/// Minimal, already minimized logging context. No raw query or source URL retained.
#[derive(Clone)]
pub struct SongDetails {
    pub chat_title:Option<String>,
    pub chat_username:Option<String>,
    pub requester:UserDetails,
    pub title:String,
    pub platform:&'static str,
    pub mode:&'static str,
}
impl SongDetails {
    pub fn capture(chat_id:i64,track:&crate::core::music::QueuedTrack,chat:Option<&teloxide::types::Chat>,user:Option<&teloxide::types::User>,platform:&str)->Self {
        // Channel-play must never label the origin group as the destination.
        let chat=chat.filter(|chat|chat.id.0==chat_id);
        let user=user.filter(|user|user.id.0==track.requested_by_id);
        let requester=user.map(UserDetails::from_user).unwrap_or_else(||UserDetails {
            id:track.requested_by_id,name:track.requested_by.clone(),username:None,
        });
        let platform=match platform.to_ascii_lowercase().as_str() {
            "youtube"=>"YouTube","telegram"=>"Telegram","spotify"=>"Spotify",
            "apple"|"apple music"=>"Apple Music","soundcloud"=>"SoundCloud",
            "jiosaavn"=>"JioSaavn","radio"|"live"=>"Live radio",
            "resso"=>"Resso",_=>"Unknown",
        };
        let mode=if track.stream_url.starts_with("downloads/") {"Local media requested"}
            else if track.stream_url.starts_with("https://")||track.stream_url.starts_with("http://") {"Direct stream requested"}
            else {"Transport selection pending"};
        Self{chat_title:chat.and_then(|chat|chat.title()).map(safe_label),
            chat_username:chat.and_then(|chat|chat.username()).map(str::to_string),
            requester:UserDetails{id:requester.id,name:safe_label(&requester.name),username:requester.username},
            title:safe_label(&track.title),platform,mode}
    }
}
fn username_label(username:Option<&str>)->String {
    username.filter(|name|!name.is_empty() && name.len()<=32 && name.chars().all(|c|c.is_ascii_alphanumeric()||c=='_'))
        .map(|name|format!("@{name}")).unwrap_or_else(||"—".into())
}
/// Compact grouped layout: single newlines inside sections; no per-field emoji rows.
fn song_queue_card(chat_id:i64,position:usize,details:&SongDetails)->String {
    let name=escape_html(&safe_label(&details.requester.name));
    let mention=if details.requester.id>0 {format!("<a href=\"tg://user?id={}\">{name}</a>",details.requester.id)}else{name};
    let ui=if premium_enabled(){"Premium UI enabled"}else{"Standard UI"};
    format!("{} <b>#Song_Queued</b>\n\n<blockquote expandable>{} <b>Chat info</b>\n• Chat: {}\n• Chat ID: <code>{chat_id}</code>\n• Username: {}\n\n{} <b>Requested by</b>\n• Name: {mention}\n• User ID: <code>{}</code>\n• Username: {}\n\n{} <b>Track details</b>\n• Track: {}\n• Source: {}\n• Queue: #{} · Pending playback</blockquote>\n\n{} <b>Mode:</b> {} · {ui}",
        pe("PLAY"),pe("USERS_GROUP"),escape_html(&safe_label(details.chat_title.as_deref().unwrap_or("Unavailable"))),
        escape_html(&username_label(details.chat_username.as_deref())),pe("USER"),details.requester.id,
        escape_html(&username_label(details.requester.username.as_deref())),pe("DOUBLE_MUSIC_NOTES"),
        escape_html(&safe_label(&details.title)),escape_html(details.platform),position.saturating_add(1),pe("LIGHTNING"),escape_html(details.mode))
}

fn safe_label(value:&str)->String {
    let lower=value.to_ascii_lowercase();
    if ["://","www.","token=","api_key","password","authorization","session=","?"].iter().any(|needle|lower.contains(needle)) {
        "[link or secret-like text omitted]".into()
    } else {value.chars().filter(|c|!c.is_control()).take(120).collect()}
}
fn identity_card(tag:&str,user:&UserDetails,chat:i64)->String {
    let username=user.username.as_deref().filter(|name|!name.is_empty() && name.len()<=32 && name.chars().all(|c|c.is_ascii_alphanumeric()||c=='_'))
        .map(|name|format!("@{name}")).unwrap_or_else(||"Not set".into());
    format!("👋 <b>{tag}</b>\n\n<blockquote expandable>{} <b>ᴜꜱᴇʀ:</b> <a href=\"tg://user?id={}\">{}</a>\n\n{} <b>ᴜꜱᴇʀɴᴀᴍᴇ:</b> {}\n{} <b>ɪᴅ:</b> <code>{}</code>\n{} <b>ᴄʜᴀᴛ:</b> <code>{chat}</code></blockquote>",
        pe("USER"),user.id,escape_html(&safe_label(&user.name)),pe("LINK"),escape_html(&username),pe("GRID"),user.id,pe("CHAT_BUBBLE"))
}
static DELIVERY_SLOTS:Lazy<Arc<tokio::sync::Semaphore>>=Lazy::new(||Arc::new(tokio::sync::Semaphore::new(32)));
/// Best-effort bounded background delivery, never a command's critical path.
pub fn enqueue(state:&Arc<AppState>,event:ActivityEvent) {
    if !should_emit(state.config.logger_id,state.db.setting_bool(0,"logger",false),event.source_chat()) {return;}
    let Ok(permit)=Arc::clone(&DELIVERY_SLOTS).try_acquire_owned() else {
        tracing::warn!("Activity log capacity reached; event dropped");return;
    };
    let state=Arc::clone(state);
    tokio::spawn(async move {let _permit=permit;emit(&state,event).await;});
}
/// Explicit /setlog destinations remain separate from owner-global logger opt-in.
pub fn enqueue_moderation(state:&Arc<AppState>,destination:i64,source_chat:i64,html:String) {
    if !should_emit(destination,true,Some(source_chat)) {return;}
    let Ok(permit)=Arc::clone(&DELIVERY_SLOTS).try_acquire_owned() else {return;};
    let state=Arc::clone(state);
    tokio::spawn(async move {
        let _permit=permit;
        // Existing moderation templates are trusted HTML. Never send link/secret-like details.
        let lower=html.to_ascii_lowercase();
        let details=if ["://","token=","password","api_key","authorization","session="].iter().any(|key|lower.contains(key)) {
            "Details omitted: link or secret-like content".into()
        } else {html};
        let card=format!("{} <b>#Moderation</b>\n\n<blockquote expandable><b>Chat:</b> <code>{source_chat}</code>\n{details}</blockquote>",pe("SHIELD_CHECK"));
        match tokio::time::timeout(Duration::from_secs(3),state.tg_rich.send_message(destination,&card,None,None,true)).await {
            Ok(Ok(_))=>{},_=>tracing::warn!("Moderation log unconfirmed; no retry"),
        }
    });
}

impl ActivityEvent {
    fn source_chat(&self)->Option<i64> {
        match self {
            Self::NewStart{chat_id,..}|Self::NewUser{chat_id,..}|Self::NewGroup{chat_id,..}
            |Self::GroupMembership{chat_id,..}|Self::PlaybackAccepted{chat_id,..}
            |Self::PlaybackFailed{chat_id}|Self::VoiceReleased{chat_id}|Self::VoiceAccepted{chat_id,..}|Self::QueueAccepted{chat_id,..}=>Some(*chat_id),
            _=>None,
        }
    }
}

struct StartupDetails<'a> {
    id: u64,
    name: &'a str,
    username: &'a str,
    owners: &'a str,
    assistants: usize,
    healthy: usize,
    calls: usize,
    premium: bool,
}

fn startup_card(details: &StartupDetails<'_>) -> String {
    startup_card_layout(details, false)
}

fn startup_card_layout(details: &StartupDetails<'_>, native: bool) -> String {
    let id = details.id.to_string();
    let username = format!("@{}", details.username);
    let platform = format!("{} / {}", std::env::consts::OS, std::env::consts::ARCH);
    let assistants = format!("{} / {} reported healthy", details.healthy, details.assistants);
    let calls = format!("{} tracked calls", details.calls);
    let transport = if cfg!(feature = "voice-native") { "Native voice compiled" } else { "Native voice disabled" };
    let title = format!("🎵 {} · #BotStarted", details.name);
    let rows: &[(&str, &str)] = &[
        ("🔑 Bot ID", &id),
        ("🧑 Name", details.name),
        ("🔗 Username", &username),
        ("📡 Owners", details.owners),
        ("🌐 Platform", &platform),
        ("🦀 Runtime", concat!("Rust · Chisa v", env!("CARGO_PKG_VERSION"))),
        ("⚙️ Transport", transport),
        ("🤝 Assistants", &assistants),
        ("🔊 Voice state", &calls),
        ("🎨 UI mode", if details.premium { "Custom emoji requested" } else { "Unicode emoji · HTML cards" }),
        ("🎧 Playback", "Not checked · start a group voice chat and use /play"),
    ];
    if native { native_table_card(&title, rows) }
    else { expandable_status_card(&title, rows) }
}

fn timestamp_ist(unix: i64) -> String {
    let Some(time) = chrono::DateTime::<chrono::Utc>::from_timestamp(unix, 0) else {
        return "Unavailable".to_string();
    };
    let offset = chrono::FixedOffset::east_opt(5 * 3600 + 30 * 60).expect("IST offset");
    time.with_timezone(&offset).format("%d %b %Y · %I:%M:%S %p IST").to_string()
}

fn stopped_card(name: &str, username: &str, started: i64, stopped: i64, uptime: &str, native: bool) -> String {
    let title = format!("#BotStopped\n❌ {name} is going offline");
    let username = format!("@{username}");
    let since = timestamp_ist(started);
    let at = timestamp_ist(stopped);
    let rows = &[
        ("🤖 Bot", username.as_str()),
        ("⏱ Started at", since.as_str()),
        ("⌛ Uptime", uptime),
        ("🤖 Clone bots", "Not managed by this process"),
        ("🕒 Shutdown at", at.as_str()),
        ("📡 Status", "Polling ended · process is shutting down"),
    ];
    if native { native_table_card(&title, rows) }
    else { expandable_status_card(&title, rows) }
}

fn activity_card(title:&str,rows:&[(&str,&str)])->String {
    let title=title.split_once(' ').map(|(_,label)|label).unwrap_or(title);
    let icon=if title.contains("Playing") || title.contains("Song") {"PLAY"}
        else if title.contains("Group") || title.contains("Bot_Added") {"USERS_GROUP"}
        else if title.contains("Failed") || title.contains("Not_Accepted") {"SHIELD_CHECK"}
        else {"CHAT_BUBBLE"};
    let mut card=format!("{} <b>{}</b>\n\n<blockquote expandable>",pe(icon),escape_html(title));
    for (index,(label,value)) in rows.iter().enumerate() {
        if index>0 {card.push_str("\n");}
        card.push_str(&format!("{} <b>{}</b>  {}",pe(["GRID","USER","CHAT_BUBBLE"][index%3]),escape_html(label),escape_html(value)));
    }
    card.push_str("</blockquote>");card
}

fn event_card(event: ActivityEvent) -> String {
    match event {
        ActivityEvent::Authenticated => status_card("🤖 Chisa · #BotStarted", &[
            ("Telegram", "Connected"),
            ("Runtime", "Rust"),
            ("Playback", "Not checked"),
        ]),
        ActivityEvent::Stopping { .. } => status_card("#BotStopped", &[("Status", "Going offline")]),
        ActivityEvent::Enabled => status_card("✅ Activity Center", &[
            ("Logging", "Enabled"),
            ("Delivery", "Test delivery"),
            ("Privacy", "No queries or media URLs"),
        ]),
        ActivityEvent::NewStart{chat_id,user}=>identity_card("#New_Start",&user,chat_id),
        ActivityEvent::NewUser{chat_id,user}=>identity_card("#New_User",&user,chat_id),
        ActivityEvent::NewGroup{chat_id,title}=>activity_card("👥 #New_Group",&[("Group",&safe_label(&title)),("Chat ID",&chat_id.to_string()),("Evidence","First acknowledged served-group registration")]),
        ActivityEvent::GroupMembership{chat_id,title,added}=>activity_card(if added {"➕ #Bot_Added"}else{"➖ #Bot_Removed"},&[("Group",&safe_label(&title)),("Chat ID",&chat_id.to_string()),("Evidence","Telegram my_chat_member update")]),
        ActivityEvent::PlaybackAccepted{chat_id,title,track_id,duration,requester}=> {
            let id=if !track_id.is_empty() && track_id.len()<=96 && track_id.chars().all(|c|c.is_ascii_alphanumeric()||c=='_'||c=='-') {track_id}else{"Omitted".into()};
            activity_card("🎧 #Playing · Transport accepted",&[("Song",&safe_label(&title)),("Track ID",&id),("Duration",&crate::utils::sysinfo::format_uptime(duration)),("Requested by",&requester.to_string()),("Chat ID",&chat_id.to_string()),("Evidence","Voice transport accepted play; audible output not verified")])
        }
        ActivityEvent::PlaybackFailed{chat_id}=>activity_card("⚠️ #Playback_Not_Accepted",&[("Chat ID",&chat_id.to_string()),("Status","Start request failed; no playback success claimed")]),
        ActivityEvent::VoiceReleased{chat_id}=>activity_card("⏹️ #Voice_Released",&[("Chat ID",&chat_id.to_string()),("Status","Local call tracking released; remote leave not certified")]),
        ActivityEvent::VoiceAccepted{chat_id,action}=>activity_card("🔊 #Voice_Action",&[("Action",action),("Chat ID",&chat_id.to_string()),("Evidence","Transport request accepted; audible state not verified")]),
        ActivityEvent::QueueAccepted { chat_id, position, details } => song_queue_card(chat_id,position,&details),
    }
}

fn should_emit(destination: i64, enabled: bool, source_chat: Option<i64>) -> bool {
    destination != 0 && enabled && source_chat != Some(destination)
}

pub async fn emit(state: &AppState, event: ActivityEvent) {
    let destination = state.config.logger_id;
    let source_chat = event.source_chat();
    if !should_emit(destination, state.db.setting_bool(0, "logger", false), source_chat) {
        return;
    }
    let (card, native_card) = match &event {
        ActivityEvent::Authenticated => {
            let info = match state.bot_info.read() {
                Ok(info) => info.clone(),
                Err(_) => {
                    tracing::warn!("Startup identity unavailable; skipping identity card");
                    return;
                }
            };
            let owners = state.config.owner_ids.iter().map(u64::to_string).collect::<Vec<_>>().join(", ");
            let details = StartupDetails {
                id: info.id, name: &info.name, username: &info.username,
                owners: if owners.is_empty() { "Not configured" } else { &owners },
                assistants: state.assistants.count(), healthy: state.assistants.healthy_count(),
                calls: state.voice.active_voice_chats().len(), premium: premium_enabled(),
            };
            (startup_card(&details), Some(startup_card_layout(&details, true)))
        }
        ActivityEvent::Stopping { started_unix, stopped_unix } => {
            let info = match state.bot_info.read() {
                Ok(info) if info.id != 0 => info.clone(),
                _ => return,
            };
            let uptime = crate::utils::sysinfo::format_uptime(state.started_at.elapsed().as_secs());
            (stopped_card(&info.name, &info.username, *started_unix, *stopped_unix, &uptime, false),
             Some(stopped_card(&info.name, &info.username, *started_unix, *stopped_unix, &uptime, true)))
        }
        _ => (event_card(event.clone()), None),
    };
    let send = async {
        match native_card {
            Some(native) => state.tg_rich.send_rich_card(destination, &native, &card).await,
            None => state.tg_rich.send_message(destination, &card, None, None, true).await,
        }
    };
    // Allow startup's explicit rejection + compatible fallback two request slots.
    let budget = match &event {
        ActivityEvent::Authenticated | ActivityEvent::Stopping { .. } => Duration::from_secs(8),
        _ => Duration::from_secs(3),
    };
    let result = tokio::time::timeout(budget, send).await;
    // Never forward raw request errors, bot tokens, media URLs or private queries.
    match result {
        Ok(Ok(_)) => {},
        Ok(Err(_)) => tracing::warn!("Activity log delivery failed; check LOGGER_ID, bot membership and send permissions"),
        Err(_) => tracing::warn!("Activity log delivery timed out; delivery is unknown, not retried"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn song_fixture()->crate::core::music::QueuedTrack {
        crate::core::music::QueuedTrack{id:"video_id".into(),title:"Love <Live> & Friends".into(),duration_secs:10,
            duration_label:"0:10".into(),stream_url:"https://media.invalid/private?token=secret".into(),
            source_url:Some("https://source.invalid/private".into()),thumbnail:None,
            kind:crate::core::music::StreamKind::Audio,requested_by:"Name <tag>".into(),requested_by_id:7,position_secs:0}
    }
    #[test]
    fn song_log_has_compact_sections_and_real_metadata_without_urls() {
        let chat:teloxide::types::Chat=serde_json::from_value(serde_json::json!({
            "id":-1001,"type":"supergroup","title":"Gamers <Paradise>","username":"Gamers_chat"
        })).unwrap();
        let user:teloxide::types::User=serde_json::from_value(serde_json::json!({
            "id":7,"is_bot":false,"first_name":"Name <tag>","username":"Player_7"
        })).unwrap();
        let details=SongDetails::capture(-1001,&song_fixture(),Some(&chat),Some(&user),"youtube");
        let card=song_queue_card(-1001,1,&details);
        for text in ["#Song_Queued","Chat info","Requested by","Track details","Gamers &lt;Paradise&gt;",
            "@Gamers_chat","tg://user?id=7","Name &lt;tag&gt;","@Player_7","Love &lt;Live&gt; &amp; Friends",
            "YouTube","#2 · Pending playback","Direct stream requested"] {
            assert!(card.contains(text),"{text}");
        }
        assert!(!card.contains("\n\n\n"));
        assert!(!card.contains("media.invalid"));assert!(!card.contains("source.invalid"));
        assert!(!card.contains("token="));assert!(!card.contains("Query:"));
        assert_eq!(card.matches("<blockquote expandable>").count(),1);
    }
    #[test]
    fn song_log_rejects_cross_chat_and_wrong_user_context() {
        let chat:teloxide::types::Chat=serde_json::from_value(serde_json::json!({
            "id":-2,"type":"supergroup","title":"Wrong tenant","username":"wrong_chat"
        })).unwrap();
        let user:teloxide::types::User=serde_json::from_value(serde_json::json!({
            "id":8,"is_bot":false,"first_name":"Wrong user","username":"wrong_user"
        })).unwrap();
        let details=SongDetails::capture(-1,&song_fixture(),Some(&chat),Some(&user),"secret_platform?token=x");
        assert!(details.chat_title.is_none());assert!(details.chat_username.is_none());
        assert!(details.requester.username.is_none());assert_eq!(details.requester.id,7);
        let card=song_queue_card(-1,0,&details);
        assert!(card.contains("Unavailable"));assert!(card.contains("• Username: —"));
        assert!(card.contains("Unknown"));assert!(!card.contains("Wrong"));assert!(!card.contains("secret_platform"));
        assert_eq!(username_label(Some("evil<name>")),"—");
        assert_eq!(username_label(None),"—");
    }
    #[test]
    fn song_log_bounds_metadata_and_reports_requested_local_mode_honestly() {
        let mut track=song_fixture();track.stream_url="downloads/file.opus".into();
        track.title="x".repeat(10000);
        let details=SongDetails::capture(-1,&track,None,None,"telegram");
        assert_eq!(details.title.len(),120);assert_eq!(details.mode,"Local media requested");
        let card=song_queue_card(-1,usize::MAX,&details);
        assert!(card.len()<4096);assert!(card.contains("Pending playback"));
        track.stream_url="unknown_source".into();track.title="https://private.invalid?token=x".into();
        let details=SongDetails::capture(-1,&track,None,None,"unknown");
        assert_eq!(details.mode,"Transport selection pending");
        assert!(!song_queue_card(-1,0,&details).contains("private.invalid"));
    }

    #[test]
    fn identity_and_playback_cards_escape_names_and_redact_links() {
        let user=UserDetails{id:7,name:"Name <tag> & {0}".into(),username:Some("Valid_user".into())};
        let card=event_card(ActivityEvent::NewStart{chat_id:-1,user});
        for value in ["#New_Start","tg://user?id=7","Name &lt;tag&gt; &amp; {0}","@Valid_user","<blockquote expandable>"] {
            assert!(card.contains(value),"{value}");
        }
        assert_eq!(safe_label("https://host.invalid/path?token=secret"),"[link or secret-like text omitted]");
        let card=event_card(ActivityEvent::PlaybackAccepted{chat_id:-1,title:"https://private.invalid/?token=secret".into(),track_id:"https://secret.invalid".into(),duration:11,requester:7});
        assert!(!card.contains("private.invalid"));assert!(!card.contains("secret.invalid"));
        assert!(card.contains("audible output not verified"));
        assert_eq!(ActivityEvent::PlaybackFailed{chat_id:-1}.source_chat(),Some(-1));
        assert!(event_card(ActivityEvent::VoiceReleased{chat_id:-1}).contains("remote leave not certified"));
    }
    #[tokio::test]
    async fn delivery_capacity_is_bounded_and_released_on_drop() {
        let slots=Arc::new(tokio::sync::Semaphore::new(2));
        let one=slots.clone().try_acquire_owned().unwrap();
        let two=slots.clone().try_acquire_owned().unwrap();
        assert!(slots.clone().try_acquire_owned().is_err());
        drop(one);assert!(slots.clone().try_acquire_owned().is_ok());drop(two);
    }

    #[test]
    fn stopped_card_uses_ist_and_does_not_invent_clone_cleanup() {
        assert_eq!(timestamp_ist(0), "01 Jan 1970 · 05:30:00 AM IST");
        assert_eq!(timestamp_ist(i64::MAX), "Unavailable");
        let card = stopped_card("Music <Bot>", "ExampleBot", 0, 3600, "1h 0m 0s", false);
        for value in ["#BotStopped", "Music &lt;Bot&gt;", "@ExampleBot", "05:30:00 AM IST",
            "06:30:00 AM IST", "1h 0m 0s", "Not managed by this process", "<blockquote expandable>"] {
            assert!(card.contains(value), "{value}");
        }
        assert!(!card.contains("clones stopped"));
        assert!(stopped_card("Bot", "ExampleBot", 0, 3600, "1h", true).contains("<table>"));
    }

    #[test]
    fn startup_identity_is_escaped_and_does_not_invent_voice_success() {
        let card = startup_card(&StartupDetails {
            id: 123, name: "Music <Bot>", username: "ExampleBot", owners: "456",
            assistants: 2, healthy: 1, calls: 0, premium: false,
        });
        for expected in ["<blockquote expandable>", "Music &lt;Bot&gt;", "@ExampleBot",
            "123", "456", "1 / 2 reported healthy", "0 tracked calls", "Unicode emoji", "Not checked"] {
            assert!(card.contains(expected), "{expected}");
        }
        for not_claimed in ["Voice chat connected", "Ready to play", "Python", "PyTgCalls", "Premium UI active"] {
            assert!(!card.contains(not_claimed), "{not_claimed}");
        }
    }

    #[test]
    fn logging_requires_destination_opt_in_and_no_self_events() {
        assert!(!should_emit(0, true, None));
        assert!(!should_emit(-1001, false, None));
        assert!(!should_emit(-1001, true, Some(-1001)));
        assert!(should_emit(-1001, true, Some(-1002)));
        assert!(should_emit(-1001, true, None));
    }

    #[test]
    fn fixed_cards_do_not_claim_playback_or_expose_queries() {
        let details=SongDetails{chat_title:None,chat_username:None,requester:UserDetails{id:7,name:"Name".into(),username:None},title:"Track".into(),platform:"Unknown",mode:"Transport selection pending"};
        let card = event_card(ActivityEvent::QueueAccepted { chat_id: -100123, position: 2, details });
        assert!(card.contains("-100123"));
        assert!(card.contains("• Queue: #3 · Pending playback"));
        assert!(!card.contains("Query:"));
        assert!(event_card(ActivityEvent::Authenticated).contains("Not checked"));
        assert!(event_card(ActivityEvent::Enabled).contains("Test delivery"));
    }
}
