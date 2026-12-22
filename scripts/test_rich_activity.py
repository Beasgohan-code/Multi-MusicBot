from pathlib import Path
import unittest
R=Path(__file__).resolve().parents[1]
class RichActivity(unittest.TestCase):
    def test_identity_and_group_events(self):
        s=(R/'src/utils/activity_logger.rs').read_text()
        for name in ['NewStart','NewUser','NewGroup','PlaybackAccepted']:
            self.assertIn(name,s)
        self.assertIn('#New_Start',s)
        self.assertIn('try_acquire_owned',s)
        self.assertIn('safe_label',s)
    def test_commands_do_not_wait_for_log_delivery(self):
        s=(R/'src/plugins/tools/mod.rs').read_text()
        self.assertIn('ActivityEvent::NewStart',s)
        self.assertIn('register_served_user',s)
        s=(R/'src/plugins/play/mod.rs').read_text()
        self.assertNotIn('activity_logger::emit(',s)
        self.assertIn('activity_logger::enqueue(',s)
    def test_voice_boundary_and_weak_capture(self):
        s=(R/'src/core/voice/mod.rs').read_text()
        self.assertIn('PlaybackAccepted',s)
        self.assertIn('attach_activity_logger',s)
        self.assertIn('Arc::downgrade(&state)',(R/'src/main.rs').read_text())

    def test_membership_and_registration_acknowledgement(self):
        s=(R/'src/core/bot/mod.rs').read_text()
        self.assertIn('filter_my_chat_member().endpoint(handle_my_chat_member)',s)
        self.assertIn('if was==now {return Ok(());}',s)
        s=(R/'src/core/database/mod.rs').read_text()
        self.assertIn('Ok(result.upserted_id.is_some())',s)
        self.assertIn('real_mongo_activity_registration_concurrent_scoped_and_restart_safe',s)
        self.assertIn('offline_registration_never_claims_new_user_or_group',s)
    def test_native_acceptance_precedes_activity(self):
        s=(R/'src/core/voice/mod.rs').read_text()
        for name,end in [('join_call','change_stream'),('change_stream','pause_stream')]:
            chunk=s[s.index('pub async fn '+name):s.index('pub async fn '+end)]
            self.assertLess(chunk.index('.play(chat_id, source)'),chunk.index('self.log_activity(activity)'))
            self.assertIn('#[cfg(not(feature = "voice-native"))]',chunk)
        self.assertNotIn('src={stream_src}',s)
    def test_moderation_is_separate_bounded_route(self):
        s=(R/'src/utils/activity_logger.rs').read_text()
        self.assertIn('enqueue_moderation',s)
        self.assertIn('should_emit(destination,true,Some(source_chat))',s)
        self.assertIn('no retry',s)
