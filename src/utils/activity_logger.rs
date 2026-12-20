//! Minimal owner-enabled Telegram activity cards, never raw console logs/queries.
use crate::core::AppState;
use crate::utils::ui_cards::{status_card, expandable_status_card, native_table_card};
use crate::utils::premium_emoji::premium_enabled;
use std::time::Duration;

#[derive(Clone, Copy)]
pub enum ActivityEvent {
    Authenticated,
    Stopping { started_unix: i64, stopped_unix: i64 },
    Enabled,
    QueueAccepted { chat_id: i64, position: usize },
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
    let title = format!("🎵 {} · Startup", details.name);
    let rows: &[(&str, &str)] = &[
        ("🔑 Bot ID", &id),
        ("🧑 Name", details.name),
        ("🔗 Username", &username),
        ("📡 Owners", details.owners),
        ("🌐 Platform", &platform),
        ("🦀 Runtime", concat!("Rust · Multi MusicBot v", env!("CARGO_PKG_VERSION"))),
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

fn event_card(event: ActivityEvent) -> String {
    match event {
        ActivityEvent::Authenticated => status_card("🤖 Multi MusicBot · Startup", &[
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
        ActivityEvent::QueueAccepted { chat_id, position } => status_card("🎵 Queue Activity", &[
            ("Chat", &chat_id.to_string()),
            ("Queue index", &position.to_string()),
            ("Request", "Accepted"),
            ("Playback", "Not checked · queue acceptance is not confirmation of playback"),
        ]),
    }
}

fn should_emit(destination: i64, enabled: bool, source_chat: Option<i64>) -> bool {
    destination != 0 && enabled && source_chat != Some(destination)
}

pub async fn emit(state: &AppState, event: ActivityEvent) {
    let destination = state.config.logger_id;
    let source_chat = match event {
        ActivityEvent::QueueAccepted { chat_id, .. } => Some(chat_id),
        _ => None,
    };
    if !should_emit(destination, state.db.setting_bool(0, "logger", false), source_chat) {
        return;
    }
    let (card, native_card) = match event {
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
            (stopped_card(&info.name, &info.username, started_unix, stopped_unix, &uptime, false),
             Some(stopped_card(&info.name, &info.username, started_unix, stopped_unix, &uptime, true)))
        }
        _ => (event_card(event), None),
    };
    let send = async {
        match native_card {
            Some(native) => state.tg_rich.send_rich_card(destination, &native, &card).await,
            None => state.tg_rich.send_message(destination, &card, None, None, true).await,
        }
    };
    // Allow startup's explicit rejection + compatible fallback two request slots.
    let budget = match event {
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
        let card = event_card(ActivityEvent::QueueAccepted { chat_id: -100123, position: 2 });
        assert!(card.contains("-100123"));
        assert!(card.contains("<b>Queue index</b>  2"));
        assert!(card.contains("not confirmation of playback"));
        assert!(!card.contains("href="));
        assert!(event_card(ActivityEvent::Authenticated).contains("Not checked"));
        assert!(event_card(ActivityEvent::Enabled).contains("Test delivery"));
    }
}
