"""Static packaging contracts, not Telegram delivery tests."""
from pathlib import Path
import struct
import unittest
ROOT = Path(__file__).resolve().parents[1]


class BannerContracts(unittest.TestCase):
    def test_png_assets_are_telegram_sized(self):
        for name in ['start', 'help', 'stats']:
            data = (ROOT / f'assets/ui/{name}.png').read_bytes()
            self.assertEqual(data[:8], b'\x89PNG\r\n\x1a\n')
            width, height = struct.unpack('>II', data[16:24])
            self.assertLessEqual(width + height, 10000)
            self.assertLessEqual(max(width, height) / min(width, height), 20)
            self.assertLess(len(data), 10_000_000)

    def test_local_assets_are_embedded_and_selected(self):
        client = (ROOT / 'src/utils/rich_msg.rs').read_text()
        for name in ['start', 'help', 'stats']:
            self.assertIn(f'include_bytes!("../../assets/ui/{name}.png")', client)
            self.assertIn(f'"builtin:{name}"', client)
        self.assertIn('if let Some(bytes) = bundled_banner(photo_url)', client)
        config = (ROOT / 'src/config/mod.rs').read_text()
        self.assertIn('get_opt("HELP_IMG_URL")', config)
        self.assertIn('"builtin:start".to_string()', config)
        self.assertIn('"builtin:stats".to_string()', config)
        tools = (ROOT / 'src/plugins/tools/mod.rs').read_text()
        self.assertIn('&state.config.help_img_url', tools)
