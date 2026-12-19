from pathlib import Path
import unittest
ROOT = Path(__file__).resolve().parents[1]


class RichCardContracts(unittest.TestCase):
    def test_startup_uses_heading_and_key_value_card(self):
        source = (ROOT / 'src/utils/activity_logger.rs').read_text()
        self.assertIn('status_card(', source)
        self.assertNotIn('Telegram bot identity verified. Playback readiness is not verified.', source)
        self.assertIn('Not checked', source)

    def test_shared_formatter_escapes_dynamic_values(self):
        source = (ROOT / 'src/utils/ui_cards.rs').read_text()
        self.assertIn('escape_html(title)', source)
        self.assertIn('escape_html(label)', source)
        self.assertIn('escape_html(value)', source)
        self.assertIn('<blockquote>', source)
