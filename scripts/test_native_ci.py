"""Native verification workflow and reproducible deployment wiring."""
from pathlib import Path
import unittest
ROOT = Path(__file__).resolve().parents[1]


class NativeCiContracts(unittest.TestCase):
    def test_native_pr_job_tests_and_builds_locked_real_voice_features(self):
        workflow = (ROOT / '.github/workflows/offline-checks.yml').read_text()
        self.assertIn('native-rust:', workflow)
        self.assertIn('cargo test --locked --features voice-native', workflow)
        self.assertIn('cargo build --locked --release --features voice-native', workflow)
        self.assertNotIn('--ignored', workflow)
        self.assertNotIn('continue-on-error', workflow)
        self.assertNotIn('secrets.', workflow)

    def test_deploy_build_respects_lockfile(self):
        docker = (ROOT / 'Dockerfile').read_text()
        self.assertIn('cargo build --release --features voice-native --locked', docker)
