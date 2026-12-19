//! Mobile-friendly heading + key/value cards using existing Telegram HTML.
//! This is the compatible fallback layout, not native HTML widget/table support.
use crate::utils::premium_emoji::escape_html;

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
    fn headings_and_table_values_are_escaped_without_losing_unicode() {
        let card = status_card("🤖 Music & more", &[("<State>", "A & B"), ("Playback", "Not checked")]);
        assert!(card.starts_with("<b>🤖 Music &amp; more</b>"));
        assert!(card.contains("<b>&lt;State&gt;</b>  A &amp; B"));
        assert!(card.ends_with("</blockquote>"));
        assert_eq!(card.matches("<blockquote>").count(), 1);
        assert!(!card.contains("<table>"));
    }
}
