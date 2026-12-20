import json
from pathlib import Path
import re
import unittest
R = Path(__file__).resolve().parents[1]
CODES = 'bn de es fr id it ml ms pa pl pt ru sw ta te uk vi'.split()
def load(code):
    return dict((k.strip(),json.loads(v)) for k,v in (line.split(':',1) for line in (R/f'strings/langs/{code}.yml').read_text().splitlines() if line and not line.startswith('#')))
class CorrectedHelpTranslations(unittest.TestCase):
    def test_corrected_play_and_playlist_are_localized(self):
        for code in CODES:
            values = load(code)
            for key,fields in [('help_play_body',{'{0}','{1}','{2}','{3}'}),('help_plist_body',{'{0}','{1}'})]:
                self.assertIn(key,values,code)
                self.assertEqual(set(re.findall(r'\{\d+\}',values[key])),fields,(code,key))
            for command in ['/vplay','/playforce','/cplay','/autoplay','/cautoplay','/instantplay','/streammode','/radio','/cradio','/streamstation']:
                self.assertIn(command,values['help_play_body'],(code,command))
            for command in ['/playplaylist','/vplayplaylist']:
                self.assertIn(command,values['help_plist_body'],(code,command))
