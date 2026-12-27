from pathlib import Path
import unittest
ROOT = Path(__file__).resolve().parents[1]


class ServiceHealthContracts(unittest.TestCase):
    def test_health_observes_shared_shutdown(self):
        source = (ROOT / 'src/web/mod.rs').read_text()
        self.assertIn('pub shutdown: CancellationToken', source)
        self.assertIn('state.shutdown.is_cancelled()', source)
        self.assertIn('StatusCode::SERVICE_UNAVAILABLE', source)
        main = (ROOT / 'src/main.rs').read_text()
        self.assertIn('shutdown: shutdown.clone()', main)

    def test_private_response_policy_and_nonblocking_scan(self):
        source = (ROOT / 'src/web/mod.rs').read_text()
        self.assertIn('"no-store"', source)
        self.assertIn('"nosniff"', source)
        self.assertIn('spawn_blocking(move || collect_snapshot(started_at))', source)
