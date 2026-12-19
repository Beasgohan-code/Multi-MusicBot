#!/usr/bin/env python3
"""Optional one-shot probe of the existing Rust /health endpoint.

No web server, self-ping loop or anti-sleep guarantee. Configure HEALTH_URL for
an external monitor; no tokens or other secrets are needed or printed.
"""
import json
import os
import sys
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
    ok, message = probe(url)
    print(message)
    return 0 if ok else 1


if __name__ == '__main__':
    sys.exit(main())
