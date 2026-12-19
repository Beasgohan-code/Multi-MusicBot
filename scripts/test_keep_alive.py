"""Real local HTTP integration for the optional probe; no external services."""
import importlib.util
import json
from pathlib import Path
import threading
import subprocess
import sys
import unittest
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

spec = importlib.util.spec_from_file_location('keep_alive', Path(__file__).resolve().parents[1] / 'keep_alive.py')
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)


class Handler(BaseHTTPRequestHandler):
    def do_GET(self):
        routes = {
            '/health': (200, json.dumps({'ok': True, 'runtime': 'rust'})),
            '/bad': (200, 'not json'),
            '/false': (200, json.dumps({'ok': False, 'runtime': 'rust'})),
            '/wrong': (200, json.dumps({'ok': True, 'runtime': 'python'})),
            '/unavailable': (503, '{}'),
            '/large': (200, 'x' * 65537),
        }
        status, body = routes.get(self.path, (302, ''))
        self.send_response(status)
        if status == 302:
            self.send_header('Location', '/health')
        self.end_headers()
        self.wfile.write(body.encode())

    def log_message(self, *args):
        pass


class ProbeTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.server = ThreadingHTTPServer(('127.0.0.1', 0), Handler)
        cls.thread = threading.Thread(target=cls.server.serve_forever, daemon=True)
        cls.thread.start()
        cls.base = f'http://127.0.0.1:{cls.server.server_port}'

    @classmethod
    def tearDownClass(cls):
        cls.server.shutdown(); cls.server.server_close(); cls.thread.join()

    def test_success_does_not_claim_playback(self):
        ok, message = module.probe(self.base + '/health')
        self.assertTrue(ok)
        self.assertIn('not checked', message)

    def test_failure_status_json_schema_size_and_redirect(self):
        for path in ['/bad', '/false', '/wrong', '/unavailable', '/large', '/redirect']:
            with self.subTest(path=path):
                self.assertFalse(module.probe(self.base + path)[0])

    def test_invalid_and_credential_urls_do_not_echo_secrets(self):
        for url in ['file:///etc/passwd', 'https://user:SECRET@example.com/health',
                    'https://example.com/health?SECRET=token', 'http://[invalid', 'https://example.com:invalid']:
            ok, message = module.probe(url)
            self.assertFalse(ok)
            self.assertNotIn('SECRET', message)

    def test_cli_exit_status_and_no_url_echo(self):
        result = subprocess.run([sys.executable, module.__file__],
                                env={'HEALTH_URL': self.base + '/health'}, capture_output=True, text=True)
        self.assertEqual(result.returncode, 0)
        self.assertNotIn(self.base, result.stdout + result.stderr)

    def test_cli_invalid_local_port_has_no_traceback(self):
        result = subprocess.run([sys.executable, module.__file__],
                                env={'PORT': 'bad'}, capture_output=True, text=True)
        self.assertEqual(result.returncode, 1)
        self.assertEqual(result.stderr, '')
