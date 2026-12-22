"""Validate local player translations without requiring optional YAML packages."""
from pathlib import Path
import json
import unittest
R=Path(__file__).resolve().parents[1]
def flat(code):
    result={}
    for line in (R/f'strings/langs/{code}.yml').read_text().splitlines():
        if ':' not in line or line.startswith('#'):continue
        k,v=line.split(':',1)
        try: result[k.strip()]=json.loads(v.strip())
        except ValueError: pass
    return result
class LocalePlayerExpansion(unittest.TestCase):
    def test_all_expanded_locales_have_real_player_labels(self):
        for code in 'bn cs da de el es fa fi fr gu he hu id it ja kn ko ml mr ms ne nl no or pa pl ps pt ro ru si sv sw ta te th uk ur vi zh bg sk fil'.split():
            d=flat(code)
            for key in ['panel_started_streaming','panel_paused','panel_title_label','panel_duration_label','panel_requested_by_label','panel_source_audio','panel_source_video','panel_btn_pause','panel_btn_resume','panel_btn_skip','panel_btn_stop','panel_btn_replay','panel_btn_playlist','panel_btn_menu','panel_btn_suggest','panel_btn_auto_on','panel_btn_auto_off','S_B_3','S_B_4']:
                self.assertTrue(d.get(key),(code,key))
                self.assertNotEqual(d[key],flat('en').get(key),(code,key))
    def test_new_languages_have_honest_starter_screens(self):
        for code in ['bg','sk','fil']:
            d=flat(code)
            for key in ['name','start_1','S_B_5','S_B_8','ST_B_6','BACK_BUTTON','CLOSE_BUTTON','lang_1','lang_2','lang_same','lang_save_failed','lang_invalid']:
                self.assertTrue(d.get(key),(code,key))
            self.assertEqual(d['start_1'].count('{0}'),1)
            self.assertIn('English fallback',(R/f'strings/langs/{code}.yml').read_text())

    def test_runtime_rejects_blank_or_incompatible_translations(self):
        s=(R/'src/utils/i18n.rs').read_text()
        self.assertIn('fn usable_translation(',s)
        self.assertIn('usable_translation(text, english)',s)
        self.assertIn('blank_and_mismatched_placeholders_use_english',s)
