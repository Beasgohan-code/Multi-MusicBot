from pathlib import Path
import unittest
R=Path(__file__).resolve().parents[1]
class AfkExtensions(unittest.TestCase):
    def test_brb_command_and_bare_off(self):
        s=(R/'src/plugins/manage/mod.rs').read_text()
        self.assertIn('"afk" | "brb"',s)
        s=(R/'src/utils/afk.rs').read_text()
        self.assertIn('"brb" | "off"',s)
        self.assertIn('Duration::from_secs(180)',s)
    def test_media_is_scoped_and_notice_cleanup_wired(self):
        s=(R/'src/core/bot/mod.rs').read_text()
        self.assertIn('send_notification(',s)
        self.assertIn('status.media_for(chat_id)',s)
        s=(R/'src/plugins/manage/mod.rs').read_text()
        self.assertIn('Status::from_message',s)
