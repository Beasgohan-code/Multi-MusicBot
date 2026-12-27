"""Imported translations must preserve English placeholder identities."""
import json
from pathlib import Path
import re
import unittest
R = Path(__file__).resolve().parents[1]
CODES = 'bn de es fr id it ml ms pa pl pt ru sw ta te uk vi'.split()
def strings(path):
    result = {}
    for line in path.read_text().splitlines():
        if ':' not in line or line.startswith('#'):
            continue
        key,value = line.split(':',1)
        try:
            result[key.strip()] = json.loads(value.strip())
        except ValueError:
            continue
    return result
class TranslationExpansion(unittest.TestCase):
    def test_real_catalogue_expansion_and_placeholder_identity(self):
        english = strings(R/'strings/langs/en.yml')
        for code in CODES:
            translated = strings(R/f'strings/langs/{code}.yml')
            self.assertGreater(len(translated), 100, code)
            for key in translated.keys() & english.keys():
                self.assertEqual(set(re.findall(r'\{\d+\}',translated[key])),
                                 set(re.findall(r'\{\d+\}',english[key])),(code,key))
