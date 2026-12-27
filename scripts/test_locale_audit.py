"""Executable audit cases; install PyYAML to run (same dependency as import tools)."""
from pathlib import Path
import tempfile
import unittest
try:
    from audit_locales import audit
except ModuleNotFoundError as error:
    if error.name != 'yaml':
        raise
    audit = None

@unittest.skipUnless(audit, 'requires PyYAML locale-tool dependency')
class LocaleAudit(unittest.TestCase):
    def check_catalogues(self, english, translated):
        with tempfile.TemporaryDirectory() as directory:
            root=Path(directory)
            target=root/'strings/langs'
            target.mkdir(parents=True)
            (target/'en.yml').write_text(english)
            (target/'xx.yml').write_text(translated)
            return audit(root)
    def test_duplicate_keys_are_errors(self):
        report=self.check_catalogues('name: English\n','name: First\nname: Second\n')
        self.assertTrue(any('duplicate key' in e for e in report['errors']))
    def test_blanks_and_placeholder_changes_are_errors(self):
        report=self.check_catalogues('a: "Hello {0}"\nb: Text\n','a: "Hola {1}"\nb: " "\n')
        self.assertEqual(len(report['errors']),2)
    def test_reordering_is_valid_and_missing_keys_are_reported(self):
        report=self.check_catalogues('a: "{0} {1}"\nb: Text\n','a: "{1} {0}"\n')
        self.assertFalse(report['errors'])
        self.assertEqual(report['locales']['xx']['missing_english_keys'],1)
