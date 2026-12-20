from pathlib import Path
import unittest
R = Path(__file__).resolve().parents[1]
class AnimationContracts(unittest.TestCase):
    def test_embedded_animation_and_rejection_only_fallback(self):
        source = (R/'src/utils/rich_msg.rs').read_text()
        self.assertIn('pub async fn send_start_animation', source)
        self.assertIn('include_bytes!("../../assets/ui/start.gif")', source)
        self.assertIn('/sendAnimation', source)
        self.assertIn('Some(400 | 404)', source)
        self.assertTrue((R/'assets/ui/start.gif').read_bytes().startswith(b'GIF89a'))
    def test_default_private_start_uses_animation_and_add_me(self):
        source = (R/'src/plugins/tools/mod.rs').read_text()
        self.assertIn('send_start_animation', source)
        self.assertIn('state.config.start_img_url == "builtin:start"', source)
        self.assertIn('S_B_5 : "Add me"', (R/'strings/langs/en.yml').read_text())
