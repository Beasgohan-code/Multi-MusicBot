"""User-selected external media contracts; not Telegram delivery tests."""
from pathlib import Path
import unittest
ROOT = Path(__file__).resolve().parents[1]
class BannerContracts(unittest.TestCase):
    def test_generated_banners_are_removed(self):
        for name in ['start','help','stats']:
            self.assertFalse((ROOT/f'assets/ui/{name}.png').exists())
        client=(ROOT/'src/utils/rich_msg.rs').read_text()
        self.assertNotIn('include_bytes!("../../assets/ui/',client)
        self.assertIn('photo_url.starts_with("builtin:")',client)
    def test_user_artwork_preserves_environment_overrides(self):
        config=(ROOT/'src/config/mod.rs').read_text()
        for key in ['HELP_IMG_URL','START_IMG_URL','STATS_IMG_URL','PING_IMG_URL']:
            self.assertIn(f'get_opt("{key}")',config)
        self.assertIn('https://iili.io/Npq7fYdz.jpg',config)
        self.assertIn('https://iili.io/UVmYMGJV.jpg',config)
        self.assertIn('send_help_media(', (ROOT/'src/plugins/tools/mod.rs').read_text())
