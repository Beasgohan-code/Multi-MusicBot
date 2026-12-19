"""Shared rich UI compatibility wiring, not runtime/render acceptance."""
from pathlib import Path
import unittest
ROOT = Path(__file__).resolve().parents[1]


class RichCompatibilityContracts(unittest.TestCase):
    def test_translations_use_emoji_mode(self):
        source = (ROOT / 'src/utils/i18n.rs').read_text()
        self.assertIn('normalize_emoji_html(text)', source)

    def test_outgoing_normalization_precedes_short_message_return(self):
        source = (ROOT / 'src/utils/rich_msg.rs').read_text()
        block = source[source.index('pub fn truncate_html('):]
        self.assertLess(block.index('normalize_emoji_html(html)'), block.index('if html.chars().count() <= limit'))
        self.assertIn('normalize_emoji_html(&s)', source)
