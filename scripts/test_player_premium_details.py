from pathlib import Path
import unittest
R=Path(__file__).resolve().parents[1]
class PremiumPlayerDetails(unittest.TestCase):
    def test_metadata_uses_registered_premium_icons(self):
        s=(R/'src/utils/rich_panels.rs').read_text()
        for part in ['title_icon = pe("MUSIC_NOTE")','duration_icon = pe("CLOCK_DURATION")','requester_icon = pe("USER")','premium_metadata_keeps_user_text_literal']:
            self.assertIn(part,s)
        self.assertIn('template.replace("⏱", &pe("CLOCK_DURATION"))',s)
