"""Fingerprint the actual Pilot inputs and completed, uncached kmutate reports."""
from collections import Counter
import csv
from hashlib import sha256
import json
import os
from pathlib import Path
import sys
import edges
from join import production
from replay import replay


def fingerprint():
    core = Path(os.environ['HISTORY_CORE'])
    root = Path.cwd()
    frozen = [Path('oracle/edges.txt'), Path('oracle/vectors.txt')]
    tests = production(core, root, edges.replay(frozen[0].read_text())) + replay(frozen[1].read_text())
    inputs = sorted(frozen + list(Path('vendor').rglob('*.lsrk')) +
                    [Path('oracle/pilot.py'), Path('oracle/pilot.rs')])
    hashes = {str(f): sha256(f.read_bytes()).hexdigest() for f in inputs}
    hashes['joined_with_tests'] = sha256(tests.encode()).hexdigest()
    pin = os.environ['K_PIN']
    key = sha256(json.dumps([pin, hashes], sort_keys=True).encode()).hexdigest()
    return dict(compiler=pin, sha256=key, inputs=hashes)


def write(out, names):
    by_file = {}
    for name in names:
        with (out / (name + '.tsv')).open() as stream:
            counts = Counter(r['result'] for r in csv.DictReader(stream, delimiter='\t'))
        if not counts or set(counts) - {'refused', 'SURVIVED'}:
            raise ValueError(f'not a completed sweep of {name}')
        by_file[name] = dict(sha256=sha256(Path(name).read_bytes()).hexdigest(),
                             tried=sum(counts.values()), refused=counts['refused'],
                             survivors=counts['SURVIVED'])
    receipt = dict(**fingerprint(), files=by_file)
    (out / 'receipt.json').write_text(json.dumps(receipt, indent=2) + '\n')
    print('Pilot sweep receipt', receipt['sha256'])


if __name__ == '__main__':
    write(Path(sys.argv[1]), sys.argv[2:])
