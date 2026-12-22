from pathlib import Path
import unittest
R=Path(__file__).resolve().parents[1]
class AfkCards(unittest.TestCase):
    def test_command_and_brb_share_card_and_optional_reason(self):
        for filename in ['src/core/bot/mod.rs','src/plugins/manage/mod.rs']:
            s=(R/filename).read_text()
            self.assertIn('afk_card(',s)
            self.assertIn('afk_status_set',s)
        s=(R/'src/plugins/manage/mod.rs').read_text()
        block=s.split('        "afk" | "brb" => {',1)[1].split('_ => return Ok(false)',1)[0]
        self.assertNotIn('"AFK".to_string()',block)
    def test_status_update_does_not_clear_existing_afk(self):
        s=(R/'src/core/bot/mod.rs').read_text()
        self.assertIn('if sender_id != 0 && !setting_afk',s)
        self.assertIn('command == "afk"',s)
