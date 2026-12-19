"""Static wiring contracts only; Rust unit tests exercise renderer behavior."""
from pathlib import Path
import unittest
ROOT = Path(__file__).resolve().parents[1]


class PlayerUiContracts(unittest.TestCase):
    def test_mobile_help_grid(self):
        text = (ROOT / 'src/plugins/tools/mod.rs').read_text()
        self.assertIn('const HELP_COLS: usize = 2;', text)
        self.assertIn('const HELP_ROWS_PER_PAGE: usize = 5;', text)

    def test_transport_and_discovery_priority(self):
        text = (ROOT / 'src/utils/rich_panels.rs').read_text()
        rows = text[text.index('pub fn main_rows('):text.index('pub fn menu_pages_rows(')]
        self.assertLess(rows.index('ADMIN Skip|'), rows.index('ADMIN Replay|'))
        self.assertLess(rows.index('PanelMarkup '), rows.index('GetSuggestions|'))

    def test_safe_bounded_caption_helper_wired_to_both_titles(self):
        text = (ROOT / 'src/utils/rich_panels.rs').read_text()
        self.assertIn('track_title_html(&track.title, track.source_url.as_deref())', text)
        self.assertIn('track_title_html(&next.title, next.source_url.as_deref())', text)
        self.assertNotIn('{dur} {minutes}', text)
