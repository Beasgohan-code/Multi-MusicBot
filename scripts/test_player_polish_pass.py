"""Source contracts, not native/live verification."""
from pathlib import Path
import unittest
R=Path(__file__).resolve().parents[1]
class PlayerPolishPass(unittest.TestCase):
    def test_status_and_empty_metadata(self):
        s=(R/'src/utils/rich_panels.rs').read_text()
        for value in ['fn now_playing_state_body','panel_paused','Untitled track','Unknown requester','fn duration_label','fn requester_html']:
            self.assertIn(value,s)
        self.assertIn('now_playing_state_body(&track, &tracks, autoplay, paused, &texts)',s)
        self.assertIn('queue.is_paused(source_chat)',s)
    def test_stream_labels_do_not_guess_provider(self):
        s=(R/'src/utils/rich_panels.rs').read_text()
        fn=s[s.index('pub fn source_label('):s.index('pub fn next_html(')]
        self.assertNotIn('youtube',fn)
        self.assertIn('panel_source_audio',fn)
        self.assertIn('panel_source_video',fn)
