from pathlib import Path
import unittest
ROOT = Path(__file__).resolve().parents[1]


class ImageLimitContracts(unittest.TestCase):
    def test_images_use_shared_bounded_reader(self):
        for name in ['src/utils/rich_msg.rs', 'src/utils/thumbnails.rs']:
            source = (ROOT / name).read_text()
            self.assertIn('read_image_response(', source)
            self.assertNotIn('resp.bytes().await', source)
            self.assertNotIn('.bytes()\n', source)

    def test_stream_limit_checked_before_append(self):
        source = (ROOT / 'src/utils/image_download.rs').read_text()
        self.assertIn('response.content_length()', source)
        self.assertIn('response.chunk().await', source)
        self.assertLess(source.index('saturating_add(chunk.len())'), source.index('extend_from_slice'))
