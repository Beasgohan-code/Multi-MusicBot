"""Actual HTTP tests for the optional Fiona-style health module."""
import importlib.util
import json
from pathlib import Path
import time
import subprocess
import selectors
import sys
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import threading
import unittest
import urllib.error
import urllib.request

spec = importlib.util.spec_from_file_location('fiona_style_health', Path(__file__).resolve().parents[1] / 'keep_alive.py')
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)


class FionaKeepAliveTests(unittest.TestCase):
    def setUp(self):
        self.server = module.start_server(host='127.0.0.1', port=0, max_age=10)
        self.base = f'http://127.0.0.1:{self.server.server_port}'

    def tearDown(self):
        module.stop_server(self.server)

    def get(self, path):
        try:
            response = urllib.request.urlopen(self.base + path, timeout=2)
        except urllib.error.HTTPError as error:
            response = error
        with response:
            return response.status, dict(response.headers), json.load(response)

    def test_live_but_not_ready_on_start(self):
        self.assertEqual(self.get('/live')[0], 200)
        self.assertEqual(self.get('/ready')[0], 503)
        self.assertFalse(self.get('/health')[2]['ok'])

    def test_ready_components_staleness_and_recovery(self):
        module.set_ready(True)
        module.beat({'telegram': True})
        self.assertEqual(self.get('/ready')[0], 200)
        module.beat({'telegram': False})
        self.assertEqual(self.get('/health')[0], 503)
        module.beat({'telegram': True})
        with self.server.state_lock:
            self.server.last_heartbeat = time.monotonic() - 11
        self.assertEqual(self.get('/ready')[0], 503)
        self.assertEqual(self.get('/live')[0], 200)
        module.beat({'telegram': True})
        self.assertEqual(self.get('/ready')[0], 200)
        module.set_ready(False)
        self.assertEqual(self.get('/ready')[0], 503)

    def test_headers_unknown_paths_and_no_bot_readiness_claim(self):
        status, headers, body = self.get('/health')
        self.assertEqual(headers['Cache-Control'], 'no-store')
        self.assertEqual(headers['X-Content-Type-Options'], 'nosniff')
        self.assertEqual(body['runtime'], 'python-health-sidecar')
        self.assertEqual(self.get('/missing')[0], 404)

    def test_repeated_start_is_idempotent_and_stop_can_restart(self):
        self.assertIs(module.start_server(host='127.0.0.1', port=0), self.server)
        module.stop_server(self.server)
        module.stop_server(self.server)
        self.server = module.start_server(host='127.0.0.1', port=0)
        self.base = f'http://127.0.0.1:{self.server.server_port}'
        self.assertEqual(self.get('/ready')[0], 503)

    def test_invalid_inputs_do_not_mark_ready(self):
        for value in [0, -1, float('nan'), float('inf')]:
            with self.assertRaises(ValueError):
                module.start_server(max_age=value)
        with self.assertRaises(ValueError):
            module.beat({'telegram': 'false'})
        with self.assertRaises(ValueError):
            module.set_ready('true')
        self.assertEqual(self.get('/ready')[0], 503)

    def test_monitor_bridges_real_http_process_health_and_failure(self):
        class RustFixture(BaseHTTPRequestHandler):
            def do_GET(self):
                body = b'{"ok":true,"runtime":"rust"}'
                self.send_response(200)
                self.end_headers()
                self.wfile.write(body)
            def log_message(self, *args):
                pass
        rust = ThreadingHTTPServer(('127.0.0.1', 0), RustFixture)
        thread = threading.Thread(target=rust.serve_forever, daemon=True)
        thread.start()
        try:
            self.assertTrue(module.monitor_once(f'http://127.0.0.1:{rust.server_port}/health'))
            self.assertEqual(self.get('/ready')[0], 200)
            self.assertFalse(module.monitor_once('file:///not-a-health-endpoint'))
            self.assertEqual(self.get('/ready')[0], 503)
        finally:
            rust.shutdown(); rust.server_close(); thread.join()

    @unittest.skipUnless(sys.platform != 'win32', 'SIGTERM/pipe selector test uses POSIX')
    def test_cli_server_liveness_and_sigterm_exit(self):
        process = subprocess.Popen([sys.executable, module.__file__, '--serve'],
                                   env={'KEEP_ALIVE_PORT': '0', 'HEALTH_URL': 'file:///invalid'},
                                   stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
        try:
            with selectors.DefaultSelector() as selector:
                selector.register(process.stdout, selectors.EVENT_READ)
                self.assertTrue(selector.select(timeout=5), 'server did not announce startup')
            line = process.stdout.readline()
            port = int(line.split('port ')[1].split(';')[0])
            with urllib.request.urlopen(f'http://127.0.0.1:{port}/live', timeout=2) as response:
                self.assertEqual(response.status, 200)
            process.terminate()
            _, error = process.communicate(timeout=5)
            self.assertEqual(process.returncode, 0, error)
        finally:
            if process.poll() is None:
                process.kill()
                process.communicate(timeout=5)
