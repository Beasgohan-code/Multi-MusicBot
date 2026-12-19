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

pub fn status_card(title: &str, rows: &[(&str, &str)]) -> String {
    let mut result = format!("<b>{}</b>\n\n<blockquote>", escape_html(title));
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
