from pathlib import Path
import unittest
R=Path(__file__).resolve().parents[1]
class DefaultChannels(unittest.TestCase):
    def test_chisa_defaults_and_override_contract(self):
        source=(R/'src/config/mod.rs').read_text()
        self.assertIn('get_opt("SUPPORT_CHANNEL")\n            .unwrap_or_else(|| "https://t.me/ChisaUpdates"',source)
        self.assertIn('get_opt("SUPPORT_GROUP")\n            .unwrap_or_else(|| "https://t.me/ChisaSupport"',source)
        example=(R/'.env.example').read_text()
        self.assertIn('SUPPORT_CHANNEL=https://t.me/ChisaUpdates',example)
        self.assertIn('SUPPORT_GROUP=https://t.me/ChisaSupport',example)
        self.assertIn('custom.support_channel',source)
        self.assertIn('custom.support_group',source)

    def test_buttons_route_to_the_correct_config_fields(self):
        source=(R/'src/utils/inline.rs').read_text()
        self.assertIn('i18n.get(lang, "S_B_4"),\n                &cfg.support_channel',source)
        self.assertIn('i18n.get(lang, "S_B_3"),\n                &cfg.support_group',source)
