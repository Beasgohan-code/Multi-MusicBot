from pathlib import Path
import unittest
R=Path(__file__).resolve().parents[1]
class TagSessionContracts(unittest.TestCase):
    def test_session_registry_and_status_are_wired(self):
        s=(R/'src/plugins/manage/mod.rs').read_text()
        for item in ['TAG_SESSIONS.start(chat_id)', '"tagstatus"', 'session.confirm(batch.len())', 'session.cancelled()']:
            self.assertIn(item,s)
        self.assertNotIn('set_setting(chat_id, "tagging"',s)
        self.assertTrue((R/'src/utils/tag_sessions.rs').exists())
    def test_media_caption_and_report_use_rich_boundary(self):
        s=(R/'src/plugins/manage/mod.rs').read_text()
        self.assertIn('caption(truncate_html(',s)
        self.assertIn('send_message(dest, truncate_html(&text, 4096))',s)

    def test_release_precedes_completion_network_request(self):
        s=(R/'src/plugins/manage/mod.rs').read_text()
        end=s.index('let progress = session.snapshot();')
        notice=s.index('let _ = say(&bot2',end)
        self.assertIn('drop(session);',s[end:notice])
        self.assertIn('if progress.confirmed >= progress.total { break; }',s)
