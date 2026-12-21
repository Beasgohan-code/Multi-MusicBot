from pathlib import Path
import unittest
R=Path(__file__).resolve().parents[1]
class ChisaMedia(unittest.TestCase):
    def test_user_images_and_chisa_defaults(self):
        s=(R/'src/config/mod.rs').read_text()
        self.assertIn('https://iili.io/Npq7fYdz.jpg',s)
        self.assertIn('https://iili.io/UVmYMGJV.jpg',s)
        self.assertNotIn('"builtin:stats".to_string()',s)
        self.assertIn('"Chisa".to_string()', (R/'src/core/mod.rs').read_text())
    def test_help_keeps_video_and_generated_art_is_removed(self):
        s=(R/'src/plugins/tools/mod.rs').read_text()
        self.assertIn('async fn send_help_media(',s)
        self.assertNotIn('send_photo_or_text(state, chat_id, &state.config.help_img_url',s)
        self.assertNotIn('include_bytes!("../../assets/ui/',(R/'src/utils/rich_msg.rs').read_text())
