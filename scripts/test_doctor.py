"""Offline diagnostics behavior tests; no external services or credentials."""
import unittest
import json
import subprocess
import sys
from pathlib import Path
from doctor import inspect_environment


class DoctorTests(unittest.TestCase):
    def valid(self):
        return dict(API_ID='123', API_HASH='a'*32, BOT_TOKEN='123:example',
                    MONGO_DB_URI='mongodb://localhost/test', OWNER_ID='123', LOGGER_ID='-100123',
                    STRING_SESSIONS='example-session', MEDIA_API_KEY='example-key')

    def test_valid_is_only_configuration_not_readiness(self):
        result = inspect_environment(self.valid())
        self.assertEqual(result['errors'], [])
        self.assertFalse(result['live_verified'])

    def test_missing_all_reported_together(self):
        self.assertGreaterEqual(len(inspect_environment({})['errors']), 8)

    def test_secrets_and_hostnames_never_echoed(self):
        env = self.valid()
        env.update(API_ID='SECRET_NUMBER', MONGO_DB_URI='https://SECRET_HOST',
                   PORT='SECRET_PORT', MEDIA_API_URL='SECRET_URL')
        self.assertNotIn('SECRET_', str(inspect_environment(env)))

    def test_port_and_id_bounds(self):
        for key, values in {'PORT':['0','65536','abc'], 'API_ID':['0','-1','2147483648'],
                            'OWNER_ID':['abc','-2'], 'LOGGER_ID':['0','abc']}.items():
            for value in values:
                with self.subTest(key=key, value=value):
                    env = self.valid(); env[key] = value
                    self.assertTrue(any(key in error for error in inspect_environment(env)['errors']))

    def test_placeholder_and_empty_sessions_rejected(self):
        for key in ['BOT_TOKEN','API_HASH','STRING_SESSIONS','MEDIA_API_KEY']:
            env = self.valid(); env[key] = 'your_placeholder'
            self.assertTrue(any(key in error for error in inspect_environment(env)['errors']))
        env = self.valid(); env['STRING_SESSIONS'] = 'one,,two'
        self.assertTrue(any('STRING_SESSIONS' in error for error in inspect_environment(env)['errors']))

    def test_compatibility_aliases(self):
        env = self.valid(); env['TOKEN'] = env.pop('BOT_TOKEN'); env['MONGO_URI'] = env.pop('MONGO_DB_URI')
        self.assertEqual(inspect_environment(env)['errors'], [])

    def test_default_database_and_insecure_media_warn(self):
        env = self.valid(); env['MEDIA_API_URL'] = 'http://example.test'
        self.assertGreaterEqual(len(inspect_environment(env)['warnings']), 2)


class DoctorCliTests(unittest.TestCase):
    def run_doctor(self, env):
        return subprocess.run([sys.executable, str(Path(__file__).with_name('doctor.py'))],
                              env=env, capture_output=True, text=True, check=False)

    def test_empty_environment_fails_with_json_without_traceback(self):
        result = self.run_doctor({})
        self.assertEqual(result.returncode, 1)
        self.assertFalse(json.loads(result.stdout)['configuration_ok'])
        self.assertEqual(result.stderr, '')

    def test_successful_cli_does_not_emit_values(self):
        env = DoctorTests().valid()
        result = self.run_doctor(env)
        self.assertEqual(result.returncode, 0)
        self.assertTrue(json.loads(result.stdout)['configuration_ok'])
        for secret in [env['BOT_TOKEN'], env['API_HASH'], env['STRING_SESSIONS'], env['MEDIA_API_KEY']]:
            self.assertNotIn(secret, result.stdout + result.stderr)
