//! Mobile-friendly heading + key/value cards using existing Telegram HTML.
//! This is the compatible fallback layout, not native HTML widget/table support.
use crate::utils::premium_emoji::escape_html;

/// Quote trusted, already-escaped HTML without nesting quotes/code blocks.
/// Not a sanitizer: dynamic values must still be escaped by their callers.
pub fn blockquote_html(html: &str) -> String {
    let lower = html.to_ascii_lowercase();
    if html.trim().is_empty() || lower.contains("<blockquote") || lower.contains("<pre") {
        html.to_string()
    } else {
        format!("<blockquote>{html}</blockquote>")
    }
}

/// Start-card layout shared by /start and home navigation. The bot link and
/// localized template are trusted HTML; Telegram display names are not.
pub fn personalized_welcome(headline: &str, bot_html: &str, template: &str, user: Option<(u64, &str)>) -> String {
    let greeting = match user {
        Some((id,user_name)) => format!("<a href=\"tg://user?id={id}\">{}</a>", escape_html(user_name)),
        None => String::new(),
    };
    let body = crate::utils::rich_msg::format_lang(template, &[bot_html, &greeting]);
    format!("<b>{} {bot_html}</b>\n\n{}",escape_html(headline),crate::utils::rich_msg::rich_md(&body))
}

/// Native Bot API rich HTML; use only with sendRichMessage, never parse_mode HTML.
pub fn native_table_card(title: &str, rows: &[(&str, &str)]) -> String {
    let mut result = format!("<h2>{}</h2><table>", escape_html(title));
    for (label, value) in rows {
        result.push_str(&format!("<tr><th>{}</th><td>{}</td></tr>", escape_html(label), escape_html(value)));
    }
    result.push_str("</table>");
    result
}

pub fn status_card(title: &str, rows: &[(&str, &str)]) -> String {
    status_card_layout(title, rows, false)
}

pub fn expandable_status_card(title: &str, rows: &[(&str, &str)]) -> String {
    status_card_layout(title, rows, true)
}

fn status_card_layout(title: &str, rows: &[(&str, &str)], expandable: bool) -> String {
    let opening = if expandable { "<blockquote expandable>" } else { "<blockquote>" };
    let mut result = format!("<b>{}</b>\n\n{opening}", escape_html(title));
    for (index, (label, value)) in rows.iter().enumerate() {
        if index > 0 { result.push('\n'); }
        result.push_str(&format!("<b>{}</b>  {}", escape_html(label), escape_html(value)));
    }
    result.push_str("</blockquote>");
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn welcome_escapes_personal_names_and_keeps_template_arguments_literal() {
        let card=personalized_welcome("Welcome to", "<b>Manager</b>",
            "<blockquote expandable>Hey {1}! I’m {0}.\n❶ Management\n❷ Moderation\n❸ Music</blockquote>\nTap <b>Help</b>.",
            Some((42,"<Beast> & {0}")));
        assert!(card.contains("tg://user?id=42"));
        assert!(card.contains("&lt;Beast&gt; &amp; {0}"));
        assert!(!card.contains("<Beast>"));
        assert_eq!(card.matches("<blockquote").count(),1);
        assert!(card.contains("❶ Management\n❷ Moderation\n❸ Music"));
        assert!(card.ends_with("Tap <b>Help</b>."));
        let anonymous=personalized_welcome("Welcome", "Bot", "{0} {1}", None);
        assert!(!anonymous.contains("tg://user"));
        assert!(!anonymous.contains("{1}"));
    }

    #[test]
    fn native_heading_table_and_expandable_fallback_escape_the_same_values() {
        let native = native_table_card("Music <Bot>", &[("Name", "A & B")]);
        assert_eq!(native, "<h2>Music &lt;Bot&gt;</h2><table><tr><th>Name</th><td>A &amp; B</td></tr></table>");
        let fallback = expandable_status_card("Music <Bot>", &[("Name", "A & B")]);
        assert!(fallback.contains("<blockquote expandable>"));
        assert!(fallback.contains("A &amp; B"));
        assert!(!fallback.contains("<table>"));
    }

    #[test]
    fn quote_layout_is_idempotent_and_preserves_existing_html() {
        let html = "<b>🎵 Now playing</b>\nTrack &amp; Artist";
        let quoted = blockquote_html(html);
        assert_eq!(quoted, format!("<blockquote>{html}</blockquote>"));
        assert_eq!(blockquote_html(&quoted), quoted);
        for preserved in ["", "  ", "<BLOCKQUOTE>Hi</BLOCKQUOTE>",
            "<blockquote expandable>Details</blockquote>", "<pre>log output</pre>"] {
            assert_eq!(blockquote_html(preserved), preserved);
        }
        // Escaped user text remains literal, not interpreted as a quote tag.
        assert_eq!(blockquote_html("&lt;blockquote&gt;"), "<blockquote>&lt;blockquote&gt;</blockquote>");
    }

    #[test]
    fn headings_and_table_values_are_escaped_without_losing_unicode() {
        let card = status_card("🤖 Music & more", &[("<State>", "A & B"), ("Playback", "Not checked")]);
        assert!(card.starts_with("<b>🤖 Music &amp; more</b>"));
        assert!(card.contains("<b>&lt;State&gt;</b>  A &amp; B"));
        assert!(card.ends_with("</blockquote>"));
        assert_eq!(card.matches("<blockquote>").count(), 1);
        assert!(!card.contains("<table>"));
    }
}
