from pathlib import Path
import unittest
ROOT = Path(__file__).resolve().parents[1]


class SnapshotContracts(unittest.TestCase):
    def test_player_snapshot_does_not_replace_live_panel(self):
        source = (ROOT / 'src/utils/rich_panels.rs').read_text()
        start = source.index('pub async fn send_snapshot(')
        end = source.index('pub async fn spawn_now_playing(', start)
        snapshot = source[start:end]
        self.assertIn('send_track_card(', snapshot)
        self.assertNotIn('self.active.', snapshot)
        self.assertNotIn('delete_message(', snapshot)
        tools = (ROOT / 'src/plugins/tools/mod.rs').read_text()
        self.assertIn('state.panels.send_snapshot(', tools)
        self.assertIn('matches!(cmd, "player" | "playing" | "cplayer" | "cplaying")', tools)
