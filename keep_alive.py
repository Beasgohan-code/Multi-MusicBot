#!/usr/bin/env python3
"""Optional health probe and Fiona-style health server for operator integrations.

Default: one-shot Rust /health probe. --serve: monitor Rust health and expose
separate liveness/readiness on KEEP_ALIVE_PORT (8081). Not an anti-sleep guarantee.
The Rust production image does not require or start this Python tool.
"""
import json
import os
import sys
import math
import signal
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import urllib.error
import urllib.parse
import urllib.request


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None


def probe(url, timeout=5):
    try:
        parsed = urllib.parse.urlsplit(url)
        if (parsed.scheme not in ('http', 'https') or not parsed.hostname
                or parsed.username or parsed.password or parsed.query or parsed.fragment):
            return False, 'Invalid health URL; use HTTP(S) without credentials, query or fragment'
        _ = parsed.port
    except (ValueError, TypeError):
        return False, 'Invalid health URL'
    try:
        request = urllib.request.Request(url, headers={'Accept': 'application/json'})
        opener = urllib.request.build_opener(NoRedirect)
        with opener.open(request, timeout=timeout) as response:
            if response.status != 200:
                return False, 'Health endpoint returned a non-200 status'
            data = response.read(65537)
        if len(data) > 65536:
            return False, 'Health response exceeded size limit'
        payload = json.loads(data)
        if not isinstance(payload, dict) or payload.get('ok') is not True or payload.get('runtime') != 'rust':
            return False, 'Health response did not identify the running Rust service'
        return True, 'Rust process responded; playback readiness is not checked'
    except (OSError, ValueError, urllib.error.URLError):
        return False, 'Health probe failed; check endpoint, process and network'


_server = None
_server_lock = threading.Lock()


class _HealthServer(ThreadingHTTPServer):
    daemon_threads = True

    def __init__(self, address, max_age):
        super().__init__(address, _HealthHandler)
        self.state_lock = threading.Lock()
        self.ready = False
        self.last_heartbeat = time.monotonic()
        self.started_at = self.last_heartbeat
        self.components = {}
        self.max_age = max_age
        self.thread = None

    def snapshot(self, live=False):
        with self.state_lock:
            age = max(0, time.monotonic() - self.last_heartbeat)
            fresh = age < self.max_age
            ready = self.ready and fresh and all(self.components.values())
            return {
                'ok': True if live else ready,
                'runtime': 'python-health-sidecar',
                'ready': ready,
                'heartbeat_fresh': fresh,
                'heartbeat_age_seconds': round(age, 3),
                'uptime_seconds': round(time.monotonic() - self.started_at, 3),
                'components': self.components.copy(),
                'playback_verified': False,
            }


class _HealthHandler(BaseHTTPRequestHandler):
    server_version = 'MultiMusicBotHealth'
    sys_version = ''

    def do_GET(self):
        self.respond()

    def do_HEAD(self):
        self.respond(head=True)

    def respond(self, head=False):
        path = urllib.parse.urlsplit(self.path).path
        if path in ('/live', '/ping'):
            body = self.server.snapshot(live=True)
            status = 200
        elif path in ('/', '/health', '/ready'):
            body = self.server.snapshot()
            status = 200 if body['ok'] else 503
        else:
            body, status = {'ok': False, 'error': 'not found'}, 404
        data = json.dumps(body).encode()
        self.send_response(status)
        self.send_header('Content-Type', 'application/json; charset=utf-8')
        self.send_header('Content-Length', str(len(data)))
        self.send_header('Cache-Control', 'no-store')
        self.send_header('X-Content-Type-Options', 'nosniff')
        self.end_headers()
        if not head:
            try:
                self.wfile.write(data)
            except (BrokenPipeError, ConnectionResetError):
                pass

    def log_message(self, *args):
        # Never log request paths or query strings.
        pass


def start_server(host=None, port=None, max_age=120):
    """Start one optional server. Repeated starts return the current instance."""
    global _server
    age = float(max_age)
    if not math.isfinite(age) or age <= 0:
        raise ValueError('max_age must be finite and positive')
    with _server_lock:
        if _server is not None:
            return _server
        host = host if host is not None else '0.0.0.0'
        port = int(port if port is not None else os.environ.get('KEEP_ALIVE_PORT', '8081'))
        if not 0 <= port <= 65535:
            raise ValueError('Invalid keep-alive port')
        server = _HealthServer((host, port), age)
        server.thread = threading.Thread(target=server.serve_forever,
                                         kwargs={'poll_interval': 0.1}, daemon=True)
        server.thread.start()
        _server = server
        return server


def beat(components=None):
    """Refresh heartbeat; component values must be actual booleans, not secrets."""
    if components is not None and (not isinstance(components, dict) or any(
            not isinstance(key, str) or len(key) > 64 or not isinstance(value, bool)
            for key, value in components.items())):
        raise ValueError('Components must map short public labels to booleans')
    with _server_lock:
        if _server is not None:
            with _server.state_lock:
                _server.last_heartbeat = time.monotonic()
                if components is not None:
                    _server.components = components.copy()


def set_ready(ready=True):
    """Set readiness explicitly; the heartbeat and components must also be healthy."""
    if not isinstance(ready, bool):
        raise ValueError('Readiness must be boolean')
    with _server_lock:
        if _server is not None:
            with _server.state_lock:
                _server.ready = ready
                if ready:
                    _server.last_heartbeat = time.monotonic()


def stop_server(server=None):
    """Stop/close the server and join its thread; safe to call repeatedly."""
    global _server
    with _server_lock:
        target = server if server is not None else _server
        if target is None or target is not _server:
            return
        with target.state_lock:
            target.ready = False
        target.shutdown()
        target.server_close()
        target.thread.join(timeout=2)
        _server = None


def monitor_once(url):
    """Bridge only Rust process health into the optional server, never playback."""
    ok, _ = probe(url)
    beat({'rust_process': ok})
    set_ready(ok)
    return ok


def serve_monitor(url):
    server = None
    try:
        server = start_server()
        parsed = urllib.parse.urlsplit(url)
        if (parsed.hostname in ('localhost', '127.0.0.1', '0.0.0.0')
                and (parsed.port or (443 if parsed.scheme == 'https' else 80)) == server.server_port):
            print('Health monitor target must not be its own listener')
            return 1
        def terminate(*_):
            raise KeyboardInterrupt()
        signal.signal(signal.SIGTERM, terminate)
        print(f'Optional health monitor listening on port {server.server_port}; no anti-sleep guarantee', flush=True)
        while True:
            monitor_once(url)
            time.sleep(30)
    except KeyboardInterrupt:
        return 0
    except (OSError, ValueError):
        print('Optional health server could not start or monitor its target')
        return 1
    finally:
        stop_server(server)


def main():
    url = os.environ.get('HEALTH_URL')
    if url is None:
        try:
            port = int(os.environ.get('PORT', '8080'))
            if not 1 <= port <= 65535:
                raise ValueError()
        except ValueError:
            print('Invalid PORT for local health probe')
            return 1
        url = f'http://127.0.0.1:{port}/health'
    if sys.argv[1:] == ['--serve']:
        return serve_monitor(url)
    if sys.argv[1:]:
        print('Usage: python3 keep_alive.py [--serve]')
        return 2
    ok, message = probe(url)
    print(message)
    return 0 if ok else 1


if __name__ == '__main__':
    sys.exit(main())
