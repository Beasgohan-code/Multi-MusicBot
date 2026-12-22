from pathlib import Path
import unittest
R=Path(__file__).resolve().parents[1]
class StartVideo(unittest.TestCase):
    def test_video_default_and_start_routing(self):
        config=(R/'src/config/mod.rs').read_text()
        self.assertIn('https://files.catbox.moe/m4i9nv.mp4',config)
        self.assertIn('START_VIDEO_URL',config)
        tools=(R/'src/plugins/tools/mod.rs').read_text()
        self.assertIn('send_start_media(',tools)
        start=tools.split('("start", _) |',1)[1].split('("help", _)',1)[0]
        self.assertIn('tokio::spawn',start)
    def test_single_video_attempt_and_acknowledged_cache(self):
        s=(R/'src/utils/rich_msg.rs').read_text()
        self.assertIn('pub async fn send_start_video(',s)
        s=s.split('pub async fn send_start_video(',1)[1].split('pub async fn send_message(',1)[0]
        self.assertIn('acknowledged_message_id',s)
        self.assertIn('"sendVideo"',s)
        self.assertIn('Duration::from_secs(8)',s)
        self.assertNotIn('download_photo',s)
