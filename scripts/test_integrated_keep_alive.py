from pathlib import Path
import unittest
R = Path(__file__).resolve().parents[1]
class IntegratedKeepAlive(unittest.TestCase):
    def test_runtime_starts_and_joins_keep_alive(self):
        s = (R/'src/main.rs').read_text()
        self.assertIn('keep_alive::run', s)
        self.assertIn('keep_alive_task.await', s)
    def test_liveness_and_safe_transport(self):
        s = (R/'src/web/mod.rs').read_text()
        self.assertIn('.route("/live"', s)
        self.assertIn('.route("/ping"', s)
        s = (R/'src/utils/keep_alive.rs').read_text()
        for item in ['RENDER_EXTERNAL_URL', 'KEEP_ALIVE_SELF_PING', 'KEEP_ALIVE_PING_URL', 'Policy::none()', 'shutdown.cancelled()', 'timing("KEEP_ALIVE_PING_TIMEOUT", 10, 1, 30)']:
            self.assertIn(item, s)

    def test_bounded_timing_configuration(self):
        s = (R/'src/utils/keep_alive.rs').read_text()
        for name in ['KEEP_ALIVE_SELF_PING_INTERVAL', 'KEEP_ALIVE_PING_TIMEOUT', 'KEEP_ALIVE_SELF_PING_START_DELAY', 'bounded_seconds', 'cancellation_interrupts_hung_request']:
            self.assertIn(name, s)
