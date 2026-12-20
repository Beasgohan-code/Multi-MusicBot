"""Expand starter locales from pinned MIT Fiona catalogues.

Operator-only tool: requires PyYAML and authenticated gh. Never copies English
into missing keys. Existing translations win; unmatched placeholders are skipped.
"""
import base64
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
from pathlib import Path
import re
import subprocess
import yaml
ROOT = Path(__file__).resolve().parents[1]
PIN = '3a56002f9ed74d209c5ea2e1a4008b29c848a410'
CODES = 'bn de es fr id it ml ms pa pl pt ru sw ta te uk vi'.split()

def fetch(code, kind="langs"):
    path = f'music/strings/{kind}/{code}.yml'
    response = subprocess.check_output(['gh','api', f'repos/Beasgohan-code/Fiona/contents/{path}?ref={PIN}'])
    data = base64.b64decode(json.loads(response)['content'])
    return code,path,data

def placeholders(value):
    return set(re.findall(r'\{\d+\}',value))

def main():
    english = yaml.safe_load((ROOT/'strings/langs/en.yml').read_text())
    previous_path = ROOT/'TRANSLATIONS.json'
    previous_report = json.loads(previous_path.read_text()) if previous_path.exists() else {}
    previous = previous_report.get('locales', {})
    report = {'repository':'https://github.com/Beasgohan-code/Fiona', 'commit':PIN,
              'license':'licenses/Fiona-AoiMusic-MIT.txt', 'locales':{}}
    for code,path,data in ThreadPoolExecutor(max_workers=4).map(fetch,CODES):
        target = ROOT/f'strings/langs/{code}.yml'
        current = yaml.safe_load(target.read_text())
        source = yaml.safe_load(data)
        added = []
        for key,value in source.items():
            if key in current or key not in english or not isinstance(value,str):
                continue
            reference = english[key]
            if not isinstance(reference,str) or placeholders(value) != placeholders(reference):
                continue
            # Do not count unchanged English text as newly translated content.
            if value == reference:
                continue
            value = value.replace('Nyxa','Multi MusicBot').replace('NYXA','Multi MusicBot').replace('TeamAoi','Multi MusicBot').replace('AoiMusic','Multi MusicBot')
            current[key] = value
            added.append(key)
        header = '# Starter locale expanded with pinned Fiona translations (MIT).\n# See TRANSLATIONS.json and licenses/Fiona-AoiMusic-MIT.txt.\n# Missing messages still use English fallback; native review pending.\n'
        target.write_text(header+''.join(f'{key}: {json.dumps(value,ensure_ascii=False)}\n' for key,value in current.items()))
        report['locales'][code] = {'source':path,'sourceSha256':hashlib.sha256(data).hexdigest(),
            'addedKeys':sorted(set(added) | set(previous.get(code, {}).get('addedKeys', []))),'catalogueKeys':len(current),
            'englishKeys':len(english),'missingKeys':sorted(set(english)-set(current))}
    if 'localDrafts' in previous_report:
        report['localDrafts'] = previous_report['localDrafts']
    helper_english = yaml.safe_load((ROOT/'strings/helpers/en.yml').read_text())
    report['helpers'] = {}
    for code,path,data in ThreadPoolExecutor(max_workers=4).map(lambda code: fetch(code, 'helpers'), CODES):
        target = ROOT/f'strings/helpers/{code}.yml'
        current = yaml.safe_load(target.read_text()) if target.exists() else {}
        source = yaml.safe_load(data)
        for key,value in source.items():
            if key in current or key not in helper_english or not isinstance(value,str):
                continue
            if placeholders(value) != placeholders(helper_english[key]) or value == helper_english[key]:
                continue
            current[key] = value.replace('Nyxa','Multi MusicBot').replace('TeamAoi','Multi MusicBot').replace('AoiMusic','Multi MusicBot')
        target.write_text('# Translated help from pinned Fiona (MIT); see TRANSLATIONS.json.\n'+''.join(
            f'{key}: {json.dumps(value,ensure_ascii=False)}\n' for key,value in current.items()))
        report['helpers'][code] = {'source':path, 'sourceSha256':hashlib.sha256(data).hexdigest(),
            'keys':sorted(current),'missingKeys':sorted(set(helper_english)-set(current)),
            'placeholders':{key:sorted(placeholders(value)) for key,value in current.items()}}
    (ROOT/'TRANSLATIONS.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')

if __name__ == '__main__':
    main()
