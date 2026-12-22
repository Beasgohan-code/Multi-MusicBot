"""Regression contracts for the empty /play channel-loading template bug."""
from pathlib import Path
import re
import unittest
R=Path(__file__).resolve().parents[1]
class PlayUsage(unittest.TestCase):
    def test_empty_request_uses_usage_not_channel_status(self):
        s=(R/'src/plugins/play/mod.rs').read_text()
        a=s.index('if query.is_empty() && !has_reply_media')
        b=s.index('let searching_txt',a)
        self.assertIn('play_usage_text',s[a:b])
        self.assertNotIn('"play_2"',s[a:b])
        self.assertIn('channelplay_usage_text',s)
    def test_original_locales_have_correct_usage_placeholders(self):
        for code in 'en ar as ckb hi my tr'.split():
            s=(R/f'strings/langs/{code}.yml').read_text()
            for key in ['play_usage','play_stream_usage']:
                m=re.search(r'^'+key+r'\s*:\s*(.*)$',s,re.M)
                self.assertIsNotNone(m,(code,key))
                self.assertEqual(re.findall(r'\{\d+\}',m[1]),['{0}'])
                self.assertNotIn('Linked channel',m[1])
