"""Fast local mirror of the original seven-pack native parity checks.

The 40 starter/expanded locales are intentionally not labelled full translations.
"""
from pathlib import Path
import re
import unittest
R=Path(__file__).resolve().parents[1]
CORE='ar as ckb hi my tr'.split()
def load(code):
    result={}
    for line in (R/f'strings/langs/{code}.yml').read_text().splitlines():
        if not line or line.startswith(('#',' ')) or ':' not in line:
            continue
        key,value=line.split(':',1)
        key=key.strip()
        if re.fullmatch(r'[A-Za-z0-9_]+',key):
            result[key]=value.strip()
    return result
class CoreLocaleParity(unittest.TestCase):
    def test_core_keys_and_placeholder_multiplicity(self):
        english=load('en')
        self.assertGreater(len(english),900)
        for code in CORE:
            locale=load(code)
            self.assertEqual(locale.keys(),english.keys(),code)
            for key,value in english.items():
                self.assertEqual(sorted(re.findall(r'\{\d+\}',value)),sorted(re.findall(r'\{\d+\}',locale[key])),(code,key))
    def test_core_emoji_identity(self):
        english=load('en')
        def emojis(text):
            return [ch for ch in text if 0x1f000<=ord(ch)<=0x1faff or 0x2600<=ord(ch)<=0x27bf or 0x2b00<=ord(ch)<=0x2bff]
        for code in CORE:
            locale=load(code)
            for key,value in english.items():
                if key!='name':
                    expected=emojis(value)
                    if key=='start_1':
                        # Approved English-only regrouping adds a welcome/AFK flower.
                        # Older translated copy is retained, not padded with an empty icon row.
                        self.assertEqual(expected.count('🌸'),1)
                        expected=[glyph for glyph in expected if glyph!='🌸']
                    self.assertEqual(expected,emojis(locale[key]),(code,key))
