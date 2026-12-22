"""Audit YAML locale integrity; requires PyYAML, like the existing import tools.

Checks duplicate keys, non-string/blank messages and numbered placeholder identity.
Reports coverage separately from translation quality (equal text may be valid).
Never copies English values into untranslated catalogues.
"""
import json
from pathlib import Path
import re
import sys
import yaml
ROOT = Path(__file__).resolve().parents[1]

class UniqueLoader(yaml.SafeLoader):
    pass

def unique_map(loader, node, deep=False):
    values = {}
    for key_node, value_node in node.value:
        key = loader.construct_object(key_node, deep=deep)
        if key in values:
            raise ValueError(f'duplicate key: {key}')
        values[key] = loader.construct_object(value_node, deep=deep)
    return values
UniqueLoader.add_constructor(yaml.resolver.BaseResolver.DEFAULT_MAPPING_TAG, unique_map)

def fields(value):
    return set(re.findall(r'\{\d+\}', value))

def audit(root=ROOT):
    paths = sorted((root/'strings/langs').glob('*.yml'))
    maps, errors = {}, []
    for path in paths:
        try:
            value = yaml.load(path.read_text(), Loader=UniqueLoader)
            if not isinstance(value, dict):
                raise ValueError('catalogue must be a mapping')
            maps[path.stem] = value
        except (ValueError, yaml.YAMLError) as error:
            errors.append(f'{path.name}: {error}')
    english = maps.get('en', {})
    report = {}
    for code, messages in maps.items():
        for key, value in messages.items():
            if not isinstance(value, str) or not value.strip():
                errors.append(f'{code}:{key}: blank or non-string message')
            elif isinstance(english.get(key), str) and fields(value) != fields(english[key]):
                errors.append(f'{code}:{key}: numbered placeholders differ')
        report[code] = {
            'messages': len(messages),
            'english_keys_present': len(messages.keys() & english.keys()),
            'missing_english_keys': len(english.keys() - messages.keys()),
            'same_as_english': sum(isinstance(value,str) and value == english.get(key) for key,value in messages.items()),
        }
    if not english:
        errors.append('English catalogue missing or empty')
    return {'english_keys':len(english),'locales':report,'errors':errors}

if __name__ == '__main__':
    report = audit()
    print(json.dumps(report, ensure_ascii=False, indent=2))
    sys.exit(bool(report['errors']))
