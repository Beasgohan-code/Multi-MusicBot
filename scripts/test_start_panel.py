"""Static start-panel wiring; native tests validate generated button payloads."""
from pathlib import Path
import unittest
ROOT = Path(__file__).resolve().parents[1]


class StartPanelContracts(unittest.TestCase):
    def test_no_repository_button_on_start(self):
        source = (ROOT / 'src/utils/inline.rs').read_text()
        panel = source[source.index('pub fn private_panel('):source.index('pub fn start_pannel(')]
        self.assertNotIn('cfg.github_repo', panel)
        self.assertNotIn('"S_B_6"', panel)
        self.assertNotIn('cfg.owner_ids', panel)
        self.assertNotIn('pbtn_user(', panel)
        self.assertNotIn('S_B_7', panel)
        self.assertNotIn('row4', panel)
