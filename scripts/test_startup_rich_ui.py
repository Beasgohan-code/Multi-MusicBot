from pathlib import Path
import unittest
ROOT = Path(__file__).resolve().parents[1]


class StartupRichUiContracts(unittest.TestCase):
    def test_startup_uses_real_identity_and_assistant_counts(self):
        source = (ROOT / 'src/utils/activity_logger.rs').read_text()
        self.assertIn('fn startup_card(', source)
        for field in ['info.id', 'info.name', 'info.username', 'state.config.owner_ids',
                      'state.assistants.healthy_count()', 'state.voice.active_voice_chats()']:
            self.assertIn(field, source)
        self.assertIn('expandable_status_card(', source)

    def test_public_welcome_is_expandable_and_localized(self):
        source = (ROOT / 'src/plugins/tools/mod.rs').read_text()
        self.assertIn('fn welcome_caption(', source)
        self.assertIn('welcome_headline', source)
        self.assertIn('<blockquote expandable>', (ROOT / 'strings/langs/en.yml').read_text())
        self.assertIn('let caption = welcome_caption(state, &lang, msg.from.as_ref());', source)

    def test_startup_log_is_after_backlog_clear(self):
        source = (ROOT / 'src/core/bot/mod.rs').read_text()
        start = source.index('pub async fn run_bot(')
        source = source[start:]
        self.assertLess(source.index('.drop_pending_updates(true)'), source.index('ActivityEvent::Authenticated'))

    def test_native_rich_transport_has_confirmed_rejection_fallback(self):
        source = (ROOT / 'src/utils/rich_msg.rs').read_text()
        self.assertIn('pub async fn send_rich_card(', source)
        self.assertIn('"sendRichMessage"', source)
        self.assertIn('"rich_message": { "html": rich_html }', source)
        self.assertIn('Some(400 | 404)', source)
        self.assertIn('delivery unknown', source)
