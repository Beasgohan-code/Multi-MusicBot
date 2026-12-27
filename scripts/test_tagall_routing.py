from pathlib import Path
import unittest
R=Path(__file__).resolve().parents[1]
class TagallRouting(unittest.TestCase):
    def test_report_trigger_is_separate_from_tagall(self):
        s=(R/'src/core/bot/mod.rs').read_text()
        self.assertIn('fn is_admin_report_trigger',s)
        block=s[s.index('fn is_admin_report_trigger'):s.index('fn is_admin_report_trigger')+300]
        self.assertNotIn('"@all"',block)
    def test_direct_moderation_text_uses_shared_emoji_formatting(self):
        s=(R/'src/plugins/manage/mod.rs').read_text()
        block=s[s.index('async fn say('):s.index('async fn usage(')]
        self.assertIn('truncate_html',block)
        self.assertIn('truncate_html(&format!("{text}',s)
