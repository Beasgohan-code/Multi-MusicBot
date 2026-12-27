"""Source guards for next-card/keyboard changes, not Telegram rendering tests."""
from pathlib import Path
import unittest
R=Path(__file__).resolve().parents[1]
class NextPlayerCard(unittest.TestCase):
    def test_next_is_a_separate_rich_preview(self):
        s=(R/'src/utils/rich_panels.rs').read_text()
        self.assertIn('fn next_preview_block(',s)
        self.assertIn('next_preview_has_separate_title_and_premium_metadata',s)
        self.assertIn('format!("\\n<b>{link}</b>")',s)
    def test_all_player_menus_use_styled_emoji_buttons(self):
        s=(R/'src/utils/rich_panels.rs').read_text()
        menu=s[s.index('pub fn menu_pages_rows('):s.index('impl PanelManager')]
        self.assertNotIn('\n                    None,',menu)
        self.assertIn('all_player_buttons_have_icons_in_rich_and_plain_modes',(R/'src/utils/rich_msg.rs').read_text())
        main=s[s.index('pub fn main_rows('):s.index('pub fn menu_pages_rows(')]
        self.assertIn('format!("GetQueued g|{vidid}")',main)
