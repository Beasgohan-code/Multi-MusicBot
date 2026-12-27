from pathlib import Path
import unittest
ROOT = Path(__file__).resolve().parents[1]


class ActivityLoggerContracts(unittest.TestCase):
    def test_real_delivery_is_gated_and_bounded(self):
        source = (ROOT / 'src/utils/activity_logger.rs').read_text()
        self.assertIn('setting_bool(0, "logger", false)', source)
        self.assertIn('Duration::from_secs(3)', source)
        self.assertIn('.send_message(', source)
        self.assertIn('source_chat != Some(destination)', source)

    def test_events_wired(self):
        self.assertIn('ActivityEvent::Authenticated', (ROOT / 'src/core/bot/mod.rs').read_text())
        self.assertIn('ActivityEvent::Enabled', (ROOT / 'src/plugins/sudo/mod.rs').read_text())
        self.assertEqual((ROOT / 'src/plugins/play/mod.rs').read_text().count('ActivityEvent::QueueAccepted'), 3)
