from pathlib import Path
import json
import unittest
R=Path(__file__).resolve().parents[1]
class ApprovedStartCopy(unittest.TestCase):
    def test_approved_grouping_and_identity(self):
        line=next(line for line in (R/'strings/langs/en.yml').read_text().splitlines() if line.startswith('start_1 '))
        text=json.loads(line.split(':',1)[1].strip())
        self.assertEqual(text.count('{0}'),1)
        self.assertIn('🌸',text)
        self.assertIn('ʏᴏᴜʀ ᴘʟᴀʏʟɪsᴛs',text)
        self.assertIn('sᴇᴛ ʏᴏᴜʀ ᴀғᴋ sᴛᴀᴛᴜs',text)
        self.assertIn('ʏᴏᴜᴛᴜʙᴇ · sᴘᴏᴛɪғʏ · sᴏᴜɴᴅᴄʟᴏᴜᴅ · ᴊɪᴏsᴀᴀᴠɴ',text)
        self.assertEqual(text.count('<blockquote>'),1)
        self.assertEqual(text.count('</blockquote>'),1)
        self.assertIn('<b>ᴄᴏᴍᴍᴀɴᴅs</b>',text)
