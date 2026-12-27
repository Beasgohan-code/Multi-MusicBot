#!/usr/bin/env python3
"""Conservative, offline deployment preflight. Never prints environment values.

This is stricter than the upstream loader and does not validate credentials,
connect to services, read .env files, or prove playback readiness.
"""
import json
import os
import sys
from urllib.parse import urlsplit


def inspect_environment(env):
    errors, warnings = [], []

    def value(key, *aliases):
        for name in (key, *aliases):
            candidate = env.get(name, '').strip()
            if candidate:
                return candidate
        return ''

    def required(key, *aliases):
        text = value(key, *aliases)
        if not text or 'your_' in text.lower():
            errors.append(f'{key}: required; replace example placeholders')
            return ''
        return text

    def integer(key, text, minimum, maximum):
        try:
            if not minimum <= int(text) <= maximum:
                raise ValueError()
        except ValueError:
            errors.append(f'{key}: integer outside supported range or missing')

    integer('API_ID', required('API_ID'), 1, 2147483647)
    api_hash = required('API_HASH')
    if api_hash and (len(api_hash) != 32 or any(c not in '0123456789abcdefABCDEF' for c in api_hash)):
        errors.append('API_HASH: expected 32 hexadecimal characters')
    token = required('BOT_TOKEN', 'TOKEN')
    if token and (':' not in token or not token.split(':', 1)[0].isdigit() or not token.split(':', 1)[1]):
        errors.append('BOT_TOKEN: expected numeric bot ID and nonempty token separated by colon')
    uri = required('MONGO_DB_URI', 'MONGO_URI', 'TEMP_MONGO_DB_URI')
    if uri:
        try:
            parsed = urlsplit(uri)
            if parsed.scheme not in ('mongodb', 'mongodb+srv') or not parsed.hostname:
                raise ValueError()
        except ValueError:
            errors.append('MONGO_DB_URI: expected MongoDB connection URI')
    if not value('DB_NAME', 'MONGO_DB_NAME'):
        warnings.append('Database name uses upstream default/temporary namespace; confirm test-data isolation')
    owners = required('OWNER_ID').replace(',', ' ').split()
    for owner in owners:
        integer('OWNER_ID', owner, 1, 2**64-1)
    logger = required('LOGGER_ID')
    integer('LOGGER_ID', logger, -(2**63), 2**63-1)
    if logger == '0':
        errors.append('LOGGER_ID: zero is not a destination')
    sessions = required('STRING_SESSIONS')
    if sessions and any(not part.strip() for part in sessions.split(',')):
        errors.append('STRING_SESSIONS: empty assistant entry')
    required('MEDIA_API_KEY')
    integer('PORT', value('PORT') or '8080', 1, 65535)
    media_url = value('MEDIA_API_URL') or 'https://www.aoinetwork.in'
    try:
        parsed = urlsplit(media_url)
        if parsed.scheme not in ('http', 'https') or not parsed.hostname or parsed.username or parsed.password:
            raise ValueError()
        if parsed.scheme == 'http':
            warnings.append('MEDIA_API_URL: plain HTTP exposes media credentials; use HTTPS')
    except ValueError:
        errors.append('MEDIA_API_URL: expected HTTP(S) URL without embedded credentials')
    return {'configuration_ok': not errors, 'live_verified': False, 'errors': errors,
            'warnings': warnings, 'next': 'Verify Mongo, Telegram authorization, native build and actual playback separately'}


if __name__ == '__main__':
    report = inspect_environment(os.environ)
    print(json.dumps(report, indent=2))
    sys.exit(0 if report['configuration_ok'] else 1)
