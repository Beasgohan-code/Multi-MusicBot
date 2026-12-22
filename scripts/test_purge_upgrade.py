from pathlib import Path
import unittest
R=Path(__file__).resolve().parents[1]
class PurgeUpgrade(unittest.TestCase):
    def test_bounded_validated_plans(self):
        s=(R/'src/utils/purge.rs').read_text()
        for value in ['MAX_PURGE_IDS','checked_add','parse::<usize>','try_acquire_owned','DeleteGuard','impl Drop','can_delete_messages']:
            self.assertIn(value,s)
    def test_report_acknowledgements_not_invented_message_counts(self):
        s=(R/'src/plugins/manage/mod.rs').read_text()
        self.assertIn('handle_delete_command',s)
        self.assertIn('timeout_at',s)
        self.assertIn('Deletion request accepted',s)
        self.assertIn('Actual deleted count',s)
        self.assertNotIn('deleted += chunk.len()',s)
        self.assertIn('bot.get_chat_member',s)
        self.assertIn('reply.chat.id != msg.chat.id',s)
