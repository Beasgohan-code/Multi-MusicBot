"""Locale catalogue contracts; translation quality still needs native review."""
import json
from pathlib import Path
import unittest
R = Path(__file__).resolve().parents[1]
CODES = 'bn gu kn ml mr or pa ta te ur ne si fa ps he id ms th vi zh ja ko es fr de it pt ru uk pl nl sv no da fi el ro hu cs sw'.split()
class MoreLanguages(unittest.TestCase):
    def test_forty_new_selectable_locales(self):
        self.assertEqual(len(CODES), 40)
        self.assertEqual(len(list((R/'strings/langs').glob('*.yml'))), 47)
        for code in CODES:
            values = {}
            for line in (R/f'strings/langs/{code}.yml').read_text().splitlines():
                if line and not line.startswith('#'):
                    key, value = line.split(':', 1)
                    self.assertNotIn(key, values)
                    values[key] = json.loads(value)
            for key in ['name','start_1','welcome_headline','S_B_5','S_B_8','ST_B_6','BACK_BUTTON','CLOSE_BUTTON','lang_1','lang_2','lang_same','lang_save_failed','lang_invalid']:
                self.assertTrue(values[key], (code,key))
            self.assertEqual(values['start_1'].count('{0}'), 1)
            self.assertIn('<b>', values['start_1'])
