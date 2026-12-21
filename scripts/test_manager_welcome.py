from pathlib import Path
import unittest
R=Path(__file__).resolve().parents[1]
class ManagerWelcome(unittest.TestCase):
    def test_start_and_back_share_personalized_card(self):
        s=(R/'src/plugins/tools/mod.rs').read_text()
        self.assertIn('welcome_caption(state, &lang, msg.from.as_ref())',s)
        self.assertIn('welcome_caption(state, &lang, Some(&q.from))',s)
        self.assertIn('personalized_welcome(',s)
    def test_layout_is_structured_and_dynamic(self):
        s=(R/'src/utils/ui_cards.rs').read_text()
        self.assertIn('pub fn personalized_welcome(',s)
        self.assertIn('tg://user?id=',s)
        self.assertIn('escape_html(user_name)',s)
        s=(R/'strings/langs/en.yml').read_text()
        self.assertIn('ʏᴏᴜʀ ɢʀᴏᴜᴘꜱ, ᴍᴀᴅᴇ ᴇᴀꜱɪᴇʀ.',s)
        self.assertIn('❶',s)
