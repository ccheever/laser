"""Keep the exact inputs run in the isolated mail mutation workspace."""
import csv
import hashlib
import json
import os
from pathlib import Path
import sys


def hashes(folder):
    names = ('detached.lsrk', 'mail.lsrk', 'data_shape.lsrk', 'mail_ops.lsrk',
             'detached_cases.lsrk', 'detached_test.sh', 'fault.mjs')
    inputs = {f: hashlib.sha256((folder/f).read_bytes()).hexdigest() for f in names}
    for name in ('detached.py', 'detached_sweep.sh'):
        inputs['oracle/' + name] = hashlib.sha256(Path(__file__).with_name(name).read_bytes()).hexdigest()
    return inputs


if __name__ == '__main__':
    out = Path(sys.argv[1])
    inputs = out/'inputs'
    with (out/'detached.tsv').open() as f:
        rows = list(csv.DictReader(f, delimiter='\t'))
    lines = (inputs/'detached.lsrk').read_text().splitlines()
    assert 0 < len(rows) <= 40
    for row in rows:
        assert row['file'] == 'detached.lsrk' and row['result'] == 'refused', row
        assert row['source'] == lines[int(row['line'])-1].strip()
    pin = os.environ.get('K_PIN') or os.environ.get('LASER_PIN') or os.environ['COMPILER_PIN']
    print(json.dumps(dict(compiler_pin=pin, command='bash oracle/detached_sweep.sh "$CARGO_TARGET_DIR/mail"',
                          inputs=hashes(inputs), seeded=len(rows),
                          refused=sum(r['result']=='refused' for r in rows)), indent=2))
