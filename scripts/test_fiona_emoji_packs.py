import hashlib
import json
from pathlib import Path
import unittest
R=Path(__file__).resolve().parents[1]
class FionaEmojiPacks(unittest.TestCase):
    def test_pinned_packs_and_runtime_wiring(self):
        manifest=json.loads((R/'assets/emoji/UPSTREAM.json').read_text())
        self.assertEqual(sum(v['entries'] for v in manifest['files'].values()),385)
        for path,meta in manifest['files'].items():
            raw=(R/path).read_bytes()
            self.assertEqual(hashlib.sha256(raw).hexdigest(),meta['sha256'])
            self.assertTrue(all(glyph and ident.isdigit() for glyph,ident in json.loads(raw)))
        source=(R/'src/utils/premium_emoji.rs').read_text()
        self.assertIn('FIONA_EMOJIS',source)
        self.assertIn('pub fn promote_emoji_html',source)
        self.assertIn('promote_emoji_html', (R/'src/utils/rich_msg.rs').read_text())
