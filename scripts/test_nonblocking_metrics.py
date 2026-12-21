"""Guard against running host scans on Telegram async workers."""
from pathlib import Path
import unittest
ROOT = Path(__file__).resolve().parents[1]
class NonblockingMetrics(unittest.TestCase):
    def test_tools_and_owner_do_not_scan_inline(self):
        for name in ['src/plugins/tools/mod.rs', 'src/plugins/sudo/mod.rs']:
            source = (ROOT/name).read_text()
            self.assertNotIn('collect_snapshot(state.started_at)', source, name)
            self.assertIn('collect_snapshot_async(state.started_at).await', source, name)
    def test_shared_scan_uses_blocking_pool(self):
        source = (ROOT/'src/utils/sysinfo.rs').read_text()
        self.assertIn('pub async fn collect_snapshot_async', source)
        self.assertIn('spawn_blocking(move || collect_snapshot(started_at))', source)
