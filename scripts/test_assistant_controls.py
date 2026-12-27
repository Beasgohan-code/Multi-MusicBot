"""Source contracts only; not MTProto/Telegram integration tests."""
from pathlib import Path
import unittest
R=Path(__file__).resolve().parents[1]
class AssistantControls(unittest.TestCase):
    def test_owner_and_scope_before_inspection(self):
        s=(R/'src/plugins/assistant_controls.rs').read_text()
        self.assertLess(s.index('config.is_owner'),s.index('state.assistants.total_count'))
        self.assertIn('msg.chat.is_private()',s)
        self.assertIn('msg.chat.is_group()',s)
        self.assertIn('assistant_controls::handle',(R/'src/plugins/sudo/mod.rs').read_text())
    def test_diagnostics_cannot_assign_or_mutate(self):
        s=(R/'src/plugins/assistant_controls.rs').read_text()
        for forbidden in ['assign_for_chat(', 'join_group_via_invite(', 'mark_healthy(', 'mark_unhealthy(', 'session.', 'get_client(', 'stream_url', 'stop_stream(', 'connect_all(']:
            self.assertNotIn(forbidden,s)
        for required in ['assigned_index(', 'get_chat_member(', 'try_acquire_owned()', 'timeout(', 'PAGE_SIZE', 'parse_positive(', 'assistant_readiness_does_not_claim_live_voice']:
            self.assertIn(required,s)
    def test_assignment_lookup_does_not_create_or_failover(self):
        s=(R/'src/core/userbot/mod.rs').read_text()
        body=s.split('pub fn assigned_index(',1)[1].split('\n    }',1)[0]
        self.assertIn('chat_assignments.get',body)
        self.assertNotIn('.insert(',body)
        self.assertNotIn('next_rr',body)
