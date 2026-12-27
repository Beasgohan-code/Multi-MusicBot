"""Expose bounded native CI error tails through the GitHub Checks API.

Used only for tests without live credentials. Does not change the cargo exit code.
"""
from pathlib import Path
import re


def annotation(text):
    clean = re.sub(r'\x1b\[[0-9;]*m', '', text)[-3000:]
    clean = clean.replace('%', '%25').replace('\r', '%0D').replace('\n', '%0A')
    # Escape expansion must also fit the Checks annotation message limit.
    return '::error title=Native Rust diagnostic::' + clean[-3000:]


if __name__ == '__main__':
    path = Path('native-test.log')
    if path.exists():
        # Seek only the tail rather than accumulating all compiler output.
        with path.open('rb') as stream:
            stream.seek(max(0, path.stat().st_size - 20000))
            print(annotation(stream.read().decode('utf-8', errors='replace')))
