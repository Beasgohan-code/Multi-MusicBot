from pathlib import Path
import unittest
R=Path(__file__).resolve().parents[1]
class ModerationExpansion(unittest.TestCase):
    def test_four_column_help(self):
        s=(R/'src/plugins/tools/mod.rs').read_text()
        self.assertIn('const HELP_COLS: usize = 4;',s)
        self.assertIn('help_category_emojis_are_distinct_after_resolution',s)
    def test_missing_commands_are_admin_gated(self):
        s=(R/'src/plugins/manage/mod.rs').read_text()
        for command in ['unwarn','raid']:
            self.assertIn('"'+command+'"',s)
            self.assertNotIn('"'+command+'"',s.split('const PUBLIC_CMDS',1)[1].split('];',1)[0])
        self.assertIn('mute_duration(cmd, &rest)',s)
    def test_raid_intercepts_before_regular_join_notice(self):
        s=(R/'src/core/bot/mod.rs').read_text().split('async fn handle_chat_join_request(',1)[1]
        self.assertLess(s.index('"raid"'),s.index('"joinrequest"'))
