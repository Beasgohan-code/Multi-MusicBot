from pathlib import Path
import unittest
R=Path(__file__).resolve().parents[1]
class StreamingCardPolish(unittest.TestCase):
    def test_caption_and_autoplay_button_have_clear_hierarchy(self):
        s=(R/'src/utils/rich_panels.rs').read_text()
        self.assertIn('compact_text(title, 72)',s)
        self.assertIn('let auto_style = Some(if autoplay',s)
        self.assertIn('<code>{dur}</code> · <i>{src}</i>',s)
        self.assertIn('if track.requested_by_id == 0',s)
    def test_extra_fiona_base_ids_are_embedded(self):
        s=(R/'src/utils/premium_emoji.rs').read_text()
        self.assertIn('assets/emoji/base.json',s)

    def test_base_pack_derivation_is_hash_pinned(self):
        import hashlib
        import json
        manifest=json.loads((R/'assets/emoji/UPSTREAM.json').read_text())
        meta=manifest['derivedFiles']['assets/emoji/base.json']
        raw=(R/'assets/emoji/base.json').read_bytes()
        self.assertEqual(hashlib.sha256(raw).hexdigest(),meta['sha256'])
        entries=json.loads(raw)
        self.assertEqual(len(entries),147)
        self.assertTrue(all(glyph and ident.isdigit() for glyph,ident in entries))
