from pathlib import Path
import unittest
R=Path(__file__).resolve().parents[1]
class LockUpgrade(unittest.TestCase):
    def test_lock_writes_publish_only_after_ack(self):
        s=(R/'src/core/database/mod.rs').read_text()
        a=s.index('pub async fn set_locks_confirmed(')
        b=s.index('pub fn is_locked(',a)
        fn=s[a:b]
        self.assertLess(fn.index('.await?'),fn.index('self.locks_cache.entry'))
        self.assertIn('MongoDB unavailable',fn)
        self.assertIn('lock_update_locks',fn)
    def test_command_reports_storage_failure(self):
        s=(R/'src/plugins/manage/mod.rs').read_text()
        fn=s[s.index('        "lock" | "unlock" =>'):s.index('        "locks" =>')]
        self.assertIn('set_locks_confirmed',fn)
        self.assertIn('manage_lock_save_unconfirmed',fn)
        self.assertNotIn('let _ =',fn)
        self.assertIn('parse_types',fn)
    def test_import_only_counts_confirmed_locks(self):
        s=(R/'src/plugins/manage/mod.rs').read_text()
        self.assertNotIn('let _ = state.db.set_lock(',s)
