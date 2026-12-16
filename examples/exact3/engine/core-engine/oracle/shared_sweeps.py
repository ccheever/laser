"""Bind a shared mutation report to the exact sibling graph and runner."""
from pathlib import Path
import hashlib
import json
import os
import re
import sys
import tempfile

import shared


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def inputs(name):
    scripts = [
        'shared/mutations.sh', 'oracle/shared.py', 'oracle/shared_sweeps.py',
        'oracle/wasm_test.js', 'oracle/mutation.py', 'oracle/clock_link.py',
        'oracle/paint_link.py', 'oracle/publication_link.py', 'oracle/scope_link.py',
    ]
    if Path('shared', name + '_wasm.js').exists():
        scripts.append('shared/' + name + '_wasm.js')
    if name == 'posted':
        scripts.append('shared/posted_driver.rs')
    modules = {}
    with tempfile.TemporaryDirectory(dir=os.environ.get('TMPDIR')) as tmp:
        root = Path(tmp)
        shared.stage(root)
        todo = [name + '_test.lsrk']
        while todo:
            filename = todo.pop()
            if filename in modules:
                continue
            path = root / filename
            modules[filename] = sha(path)
            todo.extend(re.findall(r'^from "([^"]+)" import ', path.read_text(), re.M))
    assert name + '.lsrk' in modules, name
    return dict(compiler=os.environ.get('K_PIN') or os.environ['LASER_PIN'],
                modules=modules, scripts={p: sha(Path(p)) for p in scripts})


def verify():
    current = []
    historical = []
    for path in sorted(Path('shared').glob('*-mutations.tsv')):
        name = path.name.removesuffix('-mutations.tsv')
        receipt = path.with_suffix('.json')
        if not receipt.exists():
            historical.append(name)
            continue
        data = json.loads(receipt.read_text())
        assert data['result_sha256'] == sha(path), path
        assert data['inputs'] == inputs(name), f'{name} mutation inputs have changed'
        current.append(name)
    return dict(verified=current, historical=historical)


if __name__ == '__main__':
    mode, name = sys.argv[1:]
    root = Path(os.environ['TMPDIR'])
    receipt = root / (name + '.json')
    if mode == 'start':
        receipt.write_text(json.dumps(dict(inputs=inputs(name)), sort_keys=True, indent=2) + '\n')
    elif mode == 'finish':
        data = json.loads(receipt.read_text())
        assert data['inputs'] == inputs(name), f'{name} changed during mutation run'
        data['result_sha256'] = sha(root / (name + '.tsv'))
        receipt.write_text(json.dumps(data, sort_keys=True, indent=2) + '\n')
    else:
        sys.exit('Use start or finish')
