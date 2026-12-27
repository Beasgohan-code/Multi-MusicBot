from pathlib import Path
import unittest
ROOT = Path(__file__).resolve().parents[1]


class StartupUpdateContracts(unittest.TestCase):
    def test_pending_updates_are_cleared_before_dispatch(self):
        source = (ROOT / 'src/core/bot/mod.rs').read_text()
        start = source.index('pub async fn run_bot(')
        block = source[start:source.index('// ── Enforcement', start)]
        self.assertIn('.drop_pending_updates(true)', block)
        self.assertLess(block.index('.drop_pending_updates(true)'), block.index('Dispatcher::builder'))
        self.assertIn('polling not started', block)
