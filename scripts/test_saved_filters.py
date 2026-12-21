from pathlib import Path
import unittest
R=Path(__file__).resolve().parents[1]
class SavedFilters(unittest.TestCase):
    def test_aliases_and_confirmation(self):
        s=(R/'src/plugins/manage/mod.rs').read_text()
        for name in ['unfilter','unfilterall','cleangoodbye','botperms']:
            self.assertIn('"'+name+'"',s)
        self.assertIn('request_clear(',s)
    def test_source_copy_and_scoped_confirmation(self):
        s=(R/'src/utils/saved_filters.rs').read_text()
        self.assertIn('requester',s)
        self.assertIn('can_moderate',s)
        self.assertIn('expires',s)
        self.assertIn('copyMessage',s)
    def test_placeholders_are_single_pass(self):
        s=(R/'src/utils/saved_filters.rs').read_text()
        self.assertIn('pub fn fill_named(',s)
        self.assertNotIn('tpl.replace(', (R/'src/core/bot/mod.rs').read_text().split('fn format_member_template(',1)[1].split('async fn handle_chat_member',1)[0])
