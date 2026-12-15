"""Reapply seed-1 survivors from kmutate TSVs after extending the oracle."""
import csv
from pathlib import Path
import random
import runpy
import shutil
import subprocess
import sys
import tempfile

faults = runpy.run_path(shutil.which('kmutate'))['faults']

def replay(code, name):
    with tempfile.TemporaryDirectory() as work:
        root = Path(work) / 'app'
        shutil.copytree('.', root)
        if name:
            (root/name).write_text(code)
        result = subprocess.run([sys.executable, 'oracle/replay.py'], cwd=root,
                                capture_output=True, text=True)
        if not result.returncode:
            return 'matched'
        if 'Error: laser_test_' in result.stderr or 'RuntimeError:' in result.stderr:
            return 'refused'
        if 'TimeoutExpired' in result.stderr and 'wasm.js' in result.stderr:
            return 'nontermination'
        raise SystemExit(result.stderr[-1200:])

if replay('', None) != 'matched':
    raise SystemExit('unchanged copy failed')
for file in sys.argv[1:]:
    rows = list(csv.DictReader(open(file), delimiter='\t'))
    name = rows[0]['file']
    source = Path(name).read_text()
    rng = random.Random(1)
    pool = faults(source)
    chosen = []
    for kind in (1, 2, 3):
        group = [v for v in pool if v[0] == kind]
        rng.shuffle(group)
        chosen.extend(group)
    chosen = sorted(chosen[:len(rows)], key=lambda v:source.count(chr(10),0,v[1]))
    for row, (_, start, end, rep) in zip(rows, chosen):
        line = source.count('\n',0,start)+1
        assert line == int(row['line']) and source[start:end].strip() == row['was']
        assert (rep.strip() or '(removed)') == row['became']
        if row['result'] == 'refused':
            continue
        outcome = replay(source[:start]+rep+source[end:],name)
        print(name,line,row['was'],row['became'],outcome,sep='\t',flush=True)
