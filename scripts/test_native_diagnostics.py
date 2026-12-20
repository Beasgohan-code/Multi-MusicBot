from pathlib import Path
import importlib.util
import unittest
R=Path(__file__).resolve().parents[1]
class NativeDiagnostics(unittest.TestCase):
    def test_annotation_escapes_workflow_control_characters(self):
        spec=importlib.util.spec_from_file_location('native_diagnostics',R/'scripts/annotate_native_failure.py')
        module=importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        result=module.annotation('error: failed\n::warning::injected\r100%')
        self.assertEqual(result.count('\n'),0)
        self.assertIn('%0A',result)
        self.assertIn('%25',result)
        self.assertLess(len(module.annotation(('error:%\n'*2000))),3500)
    def test_ci_preserves_cargo_failure_status(self):
        workflow=(R/'.github/workflows/offline-checks.yml').read_text()
        self.assertIn('set -o pipefail',workflow)
        self.assertIn('annotate_native_failure.py',workflow)
        self.assertIn('if: failure()',workflow)
