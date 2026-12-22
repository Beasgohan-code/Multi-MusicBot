"""Renderer wiring contract, not native render/visual acceptance."""
from pathlib import Path
import unittest
ROOT = Path(__file__).resolve().parents[1]


class FionaPlayerContracts(unittest.TestCase):
    def test_fiona_cover_sleeve_layout_is_the_active_renderer(self):
        text = (ROOT / 'src/utils/thumbnails.rs').read_text()
        active = text[text.index('pub fn render_now_playing_card('):text.index('pub async fn build_now_playing_card(')]
        self.assertIn('cover_fit(source, 390, 390)', active)
        self.assertIn('NOW IN THE ROOM', active)
        self.assertIn('REQUESTED BY', active)
        self.assertNotIn('image::open(BASE_TEMPLATE_PATH)', active)
