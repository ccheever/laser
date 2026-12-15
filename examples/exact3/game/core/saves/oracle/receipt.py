"""Compare portable claims. Native objects and host test inventories can vary."""
import hashlib
import json
import os
from pathlib import Path
import sys


def tools():
    return {name: hashlib.sha256(Path(os.environ[name]).read_bytes()).hexdigest()
            for name in ('LASER', 'LASER_LEAN_CHECK')}


def claims(data, same_platform):
    # The compiler and source define the binding. The installed linker and
    # object format affect the Wasm and native binary hashes.
    stable = {key: data[key] for key in ('compiler', 'exact3', 'rustc', 'rung1', 'rung2')}
    stable.update({key:data['sha256'][key] for key in
                   ('saves.lsrk','vectors.lsrk','routes.tsv','abi/saves.rs')})
    for key, value in data['rung3'].items():
        if key == 'bun':
            continue
        if key == 'bypass_cases':
            # Scheduling can change which caller is traced first.
            value = sorted(value)
        if not same_platform and key in ('core','dependent','extra_save_check'):
            continue
        stable[key] = value
    return stable


def compare(old, new):
    same = old.get('platform') == new['platform']
    expected, actual = claims(old, same), claims(new, same)
    different = [key for key in expected.keys() | actual.keys()
                 if expected.get(key) != actual.get(key)]
    if different:
        raise ValueError('receipt mismatch in '+', '.join(sorted(different)))


if __name__ == '__main__':
    if sys.argv[1]=='tools':
        print(json.dumps(tools()))
    else:
        compare(json.loads(Path(sys.argv[1]).read_text()), json.loads(Path('evidence.json').read_text()))
        print('Committed receipt matched')
