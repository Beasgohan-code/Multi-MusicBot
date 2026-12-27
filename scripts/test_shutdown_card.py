from pathlib import Path
import unittest
ROOT = Path(__file__).resolve().parents[1]


class ShutdownCardContracts(unittest.TestCase):
    def test_stop_event_records_process_start_and_end(self):
        main = (ROOT / 'src/main.rs').read_text()
        self.assertIn('let started_unix = chrono::Utc::now().timestamp();', main)
        self.assertIn('ActivityEvent::Stopping', main)
        self.assertIn('if bot_res.is_ok()', main)

    def test_stop_card_has_ist_and_no_clone_success_claim(self):
        source = (ROOT / 'src/utils/activity_logger.rs').read_text()
        self.assertIn('#BotStopped', source)
        self.assertIn('fn timestamp_ist(', source)
        self.assertIn('Not managed by this process', source)
        self.assertNotIn('Clone bots stopped:', source)

    def test_sigterm_requests_dispatcher_shutdown(self):
        source = (ROOT / 'src/core/bot/mod.rs').read_text()
        self.assertIn('SignalKind::terminate()', source)
        self.assertIn('dispatcher.shutdown_token()', source)
        self.assertIn('sigterm_task.abort()', source)
