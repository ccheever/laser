"""Pin the inputs and verdicts of payload samples run with the fast recipe."""
import csv
import json
import os
from pathlib import Path
import sys
import tempfile

from seed_cache import digest
from production import assemble


def inputs(root):
    files = {root/name for name in (
        'types.lsrk', 'check.sh', 'oracle/source.py', 'oracle/check.py', 'oracle/sdk.py',
        'oracle/sweep.sh', 'oracle/fast.py', 'oracle/wasm.js', 'oracle/replay.py',
        'oracle/private.lsrk', 'oracle/walk.lsrk', 'oracle/vectors.jsonl', 'oracle/directories.jsonl')}
    files.update((root/'vendor').rglob('*.lsrk'))
    hashes = {str(p.relative_to(root)): digest(p.read_bytes()) for p in files}
    # The slow path tests the complete graph. Include every staged module,
    # even a dependency the fast stage never reads.
    with tempfile.TemporaryDirectory() as d:
        work = Path(d)
        for group in ({'payload'}, None):
            assemble(root, work, group)
            prefix = 'solo/' if group else 'joined/'
            hashes.update({prefix+p.name: digest(p.read_bytes()) for p in work.glob('*.lsrk')})
    hashes['compiler'] = os.environ['K_PIN']
    return digest(json.dumps(hashes, sort_keys=True).encode())


def result(root, name):
    with (root/'oracle/mutation-sweep.tsv').open(newline='') as f:
        rows = [r for r in csv.DictReader(f, delimiter='\t') if r['file']==name]
    if not 1 <= len(rows) <= 40 or any(r['result'] not in ('refused','SURVIVED') for r in rows):
        raise ValueError('missing or invalid sweep for '+name)
    return dict(compiler=os.environ['K_PIN'], source=digest((root/name).read_bytes()),
                inputs=inputs(root), count=len(rows),
                results=digest(json.dumps(rows, sort_keys=True).encode()))


def verify(root):
    locks = json.loads((root/'oracle/sweep-inputs.json').read_bytes())
    if 'payload/walk.lsrk' not in locks:
        raise ValueError('missing walker sweep')
    for name, record in locks.items():
        if result(root, name) != record:
            raise ValueError('stale mutation sweep for '+name)
    return {name: record['count'] for name, record in locks.items()}


if __name__=='__main__':
    print(json.dumps(verify(Path(__file__).resolve().parents[1])))
