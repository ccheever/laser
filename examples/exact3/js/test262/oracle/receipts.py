"""Verify current focused sweep inputs and retain older runs as history only."""
import csv
import hashlib
import json
import os
from pathlib import Path
import sys

from sweep_stage import inputs


def digest(data):
    return hashlib.sha256(data).hexdigest()


def receipt(root, module, tsv):
    if module == "workers":
        from worker_stage import inputs as worker_inputs
        data = worker_inputs(root, module)
    else:
        data = inputs(root, module)
    runner = ('oracle/worker_stage.py' if module == 'workers' else 'oracle/sweep_stage.py', 'oracle/wasm.js')
    for path in runner:
        data[path] = (root/path).read_bytes()
    for path in (root/'vendor').rglob('*.lsrk'):
        data[str(path.relative_to(root))] = path.read_bytes()
    with tsv.open() as f:
        rows = list(csv.DictReader(f, delimiter='\t'))
    source = data[module+'.lsrk'].decode().splitlines()
    assert rows and len(rows) <= 40
    for row in rows:
        assert row['file'] == module+'.lsrk'
        assert source[int(row['line'])-1].strip() == row['source']
        assert row['result'] in ('refused', 'SURVIVED')
    return dict(compiler=os.environ['K_PIN'], module=module, edits=len(rows),
                refused=sum(r['result']=='refused' for r in rows),
                table=digest(tsv.read_bytes()),
                inputs={p:digest(b) for p,b in sorted(data.items())})


def verify():
    result = {}
    for module in ['meta', 'stream', 'bytes', 'workers']:
        base = Path('oracle/audit')/module
        expected = json.loads(base.with_suffix('.json').read_text())
        actual = receipt(Path('.'), module, base.with_suffix('.tsv'))
        if actual != expected:
            a, b = actual['inputs'], expected['inputs']
            changed = sorted(p for p in a.keys() | b.keys() if a.get(p)!=b.get(p))
            raise AssertionError(('sweep input, pin or table changed', module, changed))
        result[module] = {key:actual[key] for key in ('edits','refused','table')}
    return result


if __name__ == '__main__':
    root, module, table = sys.argv[1:]
    print(json.dumps(receipt(Path(root), module, Path(table)), indent=2))
