"""Localized help is real content, with compatible command placeholders."""
import json
from pathlib import Path
import re
import unittest
R = Path(__file__).resolve().parents[1]
CODES = 'bn de es fr id it ml ms pa pl pt ru sw ta te uk vi'.split()
class TranslatedHelpers(unittest.TestCase):
    def test_help_catalogues_and_placeholder_manifest(self):
        report = json.loads((R/'TRANSLATIONS.json').read_text())
        for code in CODES:
            path = R/f'strings/helpers/{code}.yml'
            self.assertTrue(path.exists(), code)
            data = dict((k,json.loads(v)) for k,v in (line.split(':',1) for line in path.read_text().splitlines() if line and not line.startswith('#')))
            self.assertGreaterEqual(len(data), 5, code)
            english = (R/'strings/helpers/en.yml').read_text()
            for key,value in data.items():
                block = re.search(r'^'+re.escape(key)+r':.*?(?=^[A-Za-z][^\n]*:|\Z)', english, re.M|re.S)
                self.assertIsNotNone(block, key)
                self.assertEqual(set(re.findall(r'\{\d+\}',value)), set(re.findall(r'\{\d+\}',block.group())))
                self.assertEqual(sorted(set(re.findall(r'\{\d+\}',value))),report['helpers'][code]['placeholders'][key])
                self.assertIn('<b>',value)
