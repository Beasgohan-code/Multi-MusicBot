from pathlib import Path
import unittest
ROOT = Path(__file__).resolve().parents[1]


class BlockquoteUiContracts(unittest.TestCase):
    def test_shared_send_edit_boundary_applies_quote_before_limit(self):
        source = (ROOT / 'src/utils/rich_msg.rs').read_text()
        block = source[source.index('pub fn truncate_html('):]
        self.assertLess(block.index('blockquote_html(&normalized)'), block.index('if html.chars().count() <= limit'))

    def test_quote_helper_avoids_existing_quotes_and_preformatted_blocks(self):
        source = (ROOT / 'src/utils/ui_cards.rs').read_text()
        self.assertIn('pub fn blockquote_html(', source)
        self.assertIn('lower.contains("<blockquote")', source)
        self.assertIn('lower.contains("<pre")', source)
