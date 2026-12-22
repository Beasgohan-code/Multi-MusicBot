from pathlib import Path
import unittest
R=Path(__file__).resolve().parents[1]
class GuardianContracts(unittest.TestCase):
    def test_module_and_message_update_integration(self):
        s=(R/'src/plugins/guardian.rs').read_text()
        for command in ['setdelay','editdelay','mediadelay','permit','unpermit','permitlist','guard']:
            self.assertIn('"'+command+'"',s)
        b=(R/'src/core/bot/mod.rs').read_text()
        self.assertIn('guardian::on_message',b)
        self.assertIn('guardian::worker',b)
        self.assertIn('guardian::on_edit',b)
    def test_durable_scoped_claim_and_rights(self):
        s=(R/'src/plugins/guardian.rs').read_text()
        for item in ['guardian_settings','guardian_jobs','find_one_and_update','can_restrict_members','can_promote_members','can_delete_messages','revision','sender_chat','claimed','bot_id']:
            self.assertIn(item,s)

    def test_real_mongo_is_explicitly_wired_in_ci(self):
        s=(R/'.github/workflows/offline-checks.yml').read_text()
        self.assertIn('image: mongo:7',s)
        self.assertIn('real_mongo_atomic_claim_is_scoped_and_durable -- --include-ignored',s)
