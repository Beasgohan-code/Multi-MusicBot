"""Source contracts for the new player UI; not native/live Telegram tests."""
from pathlib import Path
import unittest
R=Path(__file__).resolve().parents[1]
class PlayerRoomUI(unittest.TestCase):
    def test_new_caption_and_mobile_rows(self):
        s=(R/'src/utils/rich_panels.rs').read_text()
        self.assertIn('<b>Chisa</b> · <i>{started}</i>',s)
        self.assertIn('mobile_player_layout_keeps_stop_id_and_actions',s)
        self.assertIn('vec![1,2,2,2,2,1]',s)
    def test_stop_icon_fallback_is_transport_tested(self):
        s=(R/'src/utils/rich_msg.rs').read_text()
        self.assertIn('player_stop_custom_icon_survives_rich_serialization',s)
        self.assertIn('6066654031588107383',s)
        self.assertIn('⏹',s)

    def test_progress_and_language_safety_are_covered(self):
        s=(R/'src/utils/rich_panels.rs').read_text()
        self.assertIn('pct.is_finite()',s)
        self.assertIn('mobile_controls_cover_every_loaded_locale',s)
        self.assertIn('invalid_progress_never_looks_complete',s)
