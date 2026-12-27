from pathlib import Path
import unittest
R=Path(__file__).resolve().parents[1]
class StreamingCard(unittest.TestCase):
    def test_compact_card_and_readable_colored_buttons(self):
        s=(R/'src/utils/rich_panels.rs').read_text()
        body=s[s.index('pub fn now_playing_body('):s.index('pub fn main_rows(')]
        self.assertIn('<b>{title_link}</b>',body)
        self.assertIn('<b>Chisa</b> · <i>{started}</i>',body)
        self.assertIn('{duration_icon} <b>{dur_lbl}',body)
        self.assertIn('{requester_icon} <b>{req_lbl}',body)
        rows=s[s.index('pub fn main_rows('):s.index('pub fn menu_pages_rows(')]
        self.assertNotIn('pbtn_icon(',rows)
        for value in ['panel_btn_pause','panel_btn_resume','panel_btn_skip','panel_btn_replay','panel_btn_stop','BtnStyle::Danger','BtnStyle::Success','BtnStyle::Primary']:
            self.assertIn(value,rows)
