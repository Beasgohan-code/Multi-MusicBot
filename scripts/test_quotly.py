from pathlib import Path
import unittest
R=Path(__file__).resolve().parents[1]
class Quotly(unittest.TestCase):
    def test_local_scoped_bounded_renderer(self):
        s=(R/'src/plugins/quotes.rs').read_text()
        for value in ['source_allowed','try_acquire_owned','spawn_blocking','ImageFormat::Png','512','MAX_TEXT','parse_color','include_reply']:
            self.assertIn(value,s)
        self.assertNotIn('reqwest',s)
        self.assertNotIn('Command::new',s)
    def test_owner_custom_quotes_do_not_allow_user_impersonation(self):
        s=(R/'src/plugins/quotes.rs').read_text()
        self.assertIn('config.owner_ids.contains',s)
        self.assertIn('CUSTOM QUOTE',s)
        self.assertIn('Unsupported option',s)
        self.assertIn('quotes::handle',(R/'src/core/bot/mod.rs').read_text())
