"""Source wiring guards, not native or Telegram/Mongo integration tests."""
from pathlib import Path
import unittest
R = Path(__file__).resolve().parents[1]
class CommandPolish(unittest.TestCase):
    def test_quote_fit_and_discoverability(self):
        s = (R/'src/plugins/quotes.rs').read_text()
        self.assertIn('fn fit_body(', s)
        self.assertIn('"-bg"', s)
        self.assertIn('"-reply"', s)
        self.assertIn('word=="--"', s)
        self.assertIn('"help"|"-h"|"--help"', s)
        self.assertIn('long_tokens_wrap_without_losing_characters', s)
    def test_global_reasons_and_actionable_reports(self):
        s = (R/'src/plugins/global_actions.rs').read_text()
        self.assertIn('fn target_input(', s)
        self.assertIn('reason:Option<&str>', s)
        self.assertIn('escape_html(reason)', s)
        self.assertIn('samples:Vec<String>', s)
        self.assertIn('No Telegram restrictions were changed', s)
        self.assertIn('reason_input_rejects_controls_and_overflow', s)
