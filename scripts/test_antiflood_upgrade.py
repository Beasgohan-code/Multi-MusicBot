from pathlib import Path
import unittest
R=Path(__file__).resolve().parents[1]
class AntifloodUpgrade(unittest.TestCase):
    def test_commands_and_permissions(self):
        s=(R/'src/plugins/manage/mod.rs').read_text()
        for name in ['setfloodtimer','floodmode','clearflood']:
            self.assertIn('"'+name+'"',s)
        public=s.split('const PUBLIC_CMDS',1)[1].split('];',1)[0]
        self.assertNotIn('"flood"',public)
    def test_watcher_and_confirmed_configuration(self):
        s=(R/'src/core/bot/mod.rs').read_text()
        self.assertIn('antiflood::observe',s)
        self.assertIn('apply_flood_action',s)
        self.assertIn("'.'",s.split('const PREFIXES',1)[1].split(';',1)[0])
        s=(R/'src/utils/antiflood.rs').read_text()
        self.assertIn('.upsert(true).await?',s)
        self.assertIn('until_date',s)
