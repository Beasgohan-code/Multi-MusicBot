"""Visible branding/rich-caption contracts; not native rendering verification."""
from pathlib import Path
import re
import unittest
R=Path(__file__).resolve().parents[1]
class ChisaPlayerBrand(unittest.TestCase):
    def test_no_old_brand_on_user_visible_surfaces(self):
        paths=[R/'src/utils/thumbnails.rs',R/'src/utils/rich_panels.rs',R/'src/web/mod.rs',*sorted((R/'strings').rglob('*.yml'))]
        for path in paths:
            with self.subTest(path=str(path.relative_to(R))):
                self.assertIsNone(re.search(r'multi[ -]?musicbot',path.read_text(),re.I))
    def test_cached_artwork_has_a_brand_version(self):
        s=(R/'src/utils/thumbnails.rs').read_text()
        self.assertIn('for part in ["chisa-player-v2", title',s)

    def test_caption_keeps_compact_rich_structure(self):
        s=(R/'src/utils/rich_panels.rs').read_text()
        for part in ['<b>Chisa</b> · <i>{started}</i>','<b>{title_link}</b>','<code>{dur}</code> · <i>{src}</i>','<blockquote>{duration_icon}','requester_html(track)']:
            self.assertIn(part,s)
