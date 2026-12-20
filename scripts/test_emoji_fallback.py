"""Static emoji compatibility wiring; Rust tests cover serialized output."""
from pathlib import Path
import unittest
ROOT = Path(__file__).resolve().parents[1]


class EmojiFallbackContracts(unittest.TestCase):
    def test_premium_defaults_on_with_explicit_unicode_override(self):
        source = (ROOT / 'src/utils/premium_emoji.rs').read_text()
        self.assertIn('std::env::var("PREMIUM_EMOJIS")', source)
        self.assertIn('render_emoji(key, premium_enabled())', source)
        self.assertIn('premium_setting(None)', source)
        self.assertIn('PREMIUM_EMOJIS=true', (ROOT / '.env.example').read_text())

    def test_keyboard_fallback_at_shared_serialization_boundary(self):
        source = (ROOT / 'src/utils/rich_msg.rs').read_text()
        self.assertIn('keyboard_to_json_mode(rows, premium_enabled())', source)
        self.assertIn('button.icon_custom_emoji_id = None;', source)
        self.assertIn('fallback_for_id', source)
