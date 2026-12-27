"""Wiring checks; behavior is covered by native Rust unit tests."""
from pathlib import Path
import unittest
ROOT = Path(__file__).resolve().parents[1]

class CrossCommandHardening(unittest.TestCase):
    def test_templates_are_not_recursively_substituted(self):
        source = (ROOT / 'src/utils/rich_msg.rs').read_text()
        body = source.split('pub fn format_lang(', 1)[1].split('static RE_MD_LINK', 1)[0]
        self.assertNotIn('out.replace', body)

    def test_seek_minimum_integer_cannot_overflow(self):
        source = (ROOT / 'src/plugins/admins/mod.rs').read_text()
        self.assertNotIn('secs.abs()', source)
        self.assertIn('seek_delta(args, cmd == "seekback")', source)

    def test_downloaded_media_captions_use_shared_html_boundary(self):
        source = (ROOT / 'src/plugins/tools/mod.rs').read_text()
        self.assertIn('truncate_html(&escape_html(&meta.title), 1024)', source)
        self.assertNotIn('.caption(meta.title.clone())', source)

    def test_queue_position_arithmetic_is_bounded(self):
        source = (ROOT / 'src/core/music/mod.rs').read_text()
        self.assertNotIn('track.position_secs as i64 + delta_secs', source)
        self.assertNotIn('track.position_secs += delta_secs', source)
