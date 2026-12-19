"""Static ping wiring/translation contracts, not latency benchmarks."""
from pathlib import Path
import json
import unittest
ROOT = Path(__file__).resolve().parents[1]


class PingContracts(unittest.TestCase):
    def block(self):
        source = (ROOT / 'src/plugins/tools/mod.rs').read_text()
        return source[source.index('        ("ping", _)'):source.index('        ("stats", _)')]

    def test_text_only_probe_no_image_or_system_scan(self):
        block = self.block()
        self.assertNotIn('send_photo_cached', block)
        self.assertNotIn('collect_snapshot', block)
        self.assertIn('.send_message(', block)
        self.assertLess(block.index('let t0 ='), block.index('.send_message('))
        self.assertLess(block.index('.send_message('), block.index('let latency_ms ='))

    def test_no_fake_value_after_failed_probe_and_edit_has_fallback(self):
        block = self.block()
        self.assertIn('Ping probe delivery failed', block)
        self.assertIn('Ping status edit failed', block)
        self.assertGreaterEqual(block.count('.send_message('), 2)
        self.assertIn('return Ok(true);', block)

    def test_translations_have_one_measurement_no_callback_or_resource_values(self):
        for path in (ROOT / 'strings/langs').glob('*.yml'):
            line = next(line for line in path.read_text().splitlines() if line.startswith('ping_status_panel'))
            template = json.loads(line.split(':', 1)[1].strip())
            self.assertEqual(template.count('{2}'), 1, path)
            for old in ['{6}', '{8}', '{10}', '{11}']:
                self.assertNotIn(old, template, path)
