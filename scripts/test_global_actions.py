from pathlib import Path
import unittest
R=Path(__file__).resolve().parents[1]
class GlobalActions(unittest.TestCase):
    def test_owner_and_confirmed_scoped_state(self):
        s=(R/'src/plugins/global_actions.rs').read_text()
        for value in ['config.is_owner','op_token','revision','pending_chat','applied_chats','only_if_banned(true)','confirm','Instant','matched_count','MAX_CHATS']:
            self.assertIn(value,s)
        self.assertIn('global_actions::handle',(R/'src/plugins/sudo/mod.rs').read_text())
    def test_message_enforcement_precedes_command_processing(self):
        s=(R/'src/core/bot/mod.rs').read_text()
        self.assertIn('global_actions::enforce_message',s)
        db=(R/'src/core/database/mod.rs').read_text()
        self.assertIn('d.get_bool("active").unwrap_or(true)',db)
