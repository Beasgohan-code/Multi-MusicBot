//! Minimal owner-enabled Telegram activity cards, never raw console logs/queries.
use crate::core::AppState;
use crate::utils::ui_cards::status_card;
use std::time::Duration;

#[derive(Clone, Copy)]
pub enum ActivityEvent {
    Authenticated,
    Enabled,
    QueueAccepted { chat_id: i64, position: usize },
}

fn event_card(event: ActivityEvent) -> String {
    match event {
        ActivityEvent::Authenticated => status_card("🤖 Multi MusicBot · Startup", &[
            ("Telegram", "Connected"),
            ("Runtime", "Rust"),
            ("Playback", "Not checked"),
        ]),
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
    let result = tokio::time::timeout(Duration::from_secs(3), state.tg_rich.send_message(
        destination, &event_card(event), None, None, true,
    )).await;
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
