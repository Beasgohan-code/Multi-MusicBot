"""Offline import/deployment contracts; does not substitute for cargo/live tests."""
import hashlib
import json
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[1]


class ImportContracts(unittest.TestCase):
    def test_upstream_files_and_documented_patches(self):
        manifest = json.loads((ROOT / 'UPSTREAM.json').read_text())
        for name, digest in manifest['files'].items():
            with self.subTest(path=name):
                expected = manifest.get('localChanges', {}).get(name, {}).get('sha256', digest)
                self.assertEqual(hashlib.sha256((ROOT / name).read_bytes()).hexdigest(), expected)

    def test_visible_branding(self):
        self.assertIn('Hello from Multi MusicBot', (ROOT / 'src/web/mod.rs').read_text())
        for name in ['src/utils/rich_panels.rs', 'src/utils/thumbnails.rs']:
            self.assertNotIn('"AoiMusic"', (ROOT / name).read_text())
        for path in (ROOT / 'strings/langs').glob('*.yml'):
            self.assertNotIn('TeamAoi', path.read_text())
        self.assertTrue((ROOT / 'README.md').read_text().startswith('# Multi MusicBot'))

    def test_render_native_deployment(self):
        config = (ROOT / 'render.yaml').read_text()
        for value in ['runtime: docker', 'dockerfilePath: ./Dockerfile', 'healthCheckPath: /health', 'numInstances: 1', 'autoDeploy: false']:
            self.assertIn(value, config)
        docker = (ROOT / 'Dockerfile').read_text()
        self.assertIn('cargo build --release --features voice-native', docker)
        self.assertIn('CMD ["/usr/local/bin/aoitgmusicbot"]', docker)
        self.assertIn('0.0.0.0:{port}', (ROOT / 'src/web/mod.rs').read_text())

    def test_previous_app_removed(self):
        for name in ['package.json', 'vendor/playeon', 'apps', 'deploy/render/full-nginx.conf']:
            self.assertFalse((ROOT / name).exists(), name)


if __name__ == '__main__':
    unittest.main()
