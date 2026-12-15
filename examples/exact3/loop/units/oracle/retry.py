"""Reproduce the exact timed-out K edits from the original sweep."""
import csv
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time


def changed(row):
    path = Path(row['file'])
    lines = path.read_text().splitlines(keepends=True)
    i = int(row['line']) - 1
    line = lines[i]
    assert line.strip().startswith(row['source'])
    # The retained source from the timeout identifies the first
    # comparison on the file-and-suffix line.
    if path.name=='copies.lsrk' and i==12:
        assert row['was']=='1' and row['became']=='2'
        assert 'declarations[5*j])==1 and' in line
    else:
        assert line.count(row['was']) == 1, (line, row)
    lines[i] = line.replace(row['was'], row['became'], 1)
    return ''.join(lines)


def digest(code):
    return hashlib.sha256(code.encode()).hexdigest()


def rerun(row, mode, folder):
    name = row['file']
    variant = changed(row)
    if mode == 'warning_order':
        parts = ['warning_order.lsrk']
        prefix = Path('budget.lsrk').read_text().split('fn lo_units_command_cmp')[0]
    else:
        assert mode == 'copies'
        parts = ['catalog.lsrk', 'budget.lsrk', 'copy_keys.lsrk', 'copies.lsrk']
        prefix = ''
    assert name in parts
    source = prefix + ''.join(variant if p == name else Path(p).read_text() for p in parts)
    (folder/'source.lsrk').write_text(source)
    start = time.monotonic()
    subprocess.run([os.environ['LASER'], 'build', 'source.lsrk', '--dev', '--lean',
                    '--target=wasm32', '-o', 'check.wasm'], cwd=folder, check=True, timeout=240)
    p = subprocess.run(['node', 'oracle/'+mode+'.js', folder/'check.wasm', 'oracle/'+mode+'.jsonl'],
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, timeout=120)
    assert p.returncode != 0 and 'AssertionError' in p.stdout, p.stdout[-500:]
    diagnostic = p.stdout[p.stdout.index('AssertionError'):].split('\n    at ')[0].strip()
    return dict(file=name,line=row['line'],was=row['was'],became=row['became'],
                sha256=digest(variant),seconds=round(time.monotonic()-start,2),
                diagnostic=diagnostic[:220],result='refused')


def verify(rows, prefix):
    path = Path('oracle',prefix+'retries.json')
    reports = json.loads(path.read_text())
    assert len(rows) == len(reports)
    for row,r in zip(rows,reports):
        assert all(r[k]==row[k] for k in ('file','line','was','became'))
        assert r['sha256']==digest(changed(row))
        assert r['result']=='refused' and 'AssertionError' in r['diagnostic']
    return dict(command='python3 -B oracle/retry.py '+prefix[:-1],refused=len(reports),
                output=str(path))


if __name__ == '__main__':
    key, = sys.argv[1:]
    assert key in ('copies','warning_order')
    with Path('oracle',key+'-kmutate.tsv').open() as stream:
        rows=[r for r in csv.DictReader(stream,delimiter='\t') if r['result'] not in ('refused','SURVIVED')]
    assert rows
    with tempfile.TemporaryDirectory() as d:
        folder=Path(d)
        answers=[rerun(row,key,folder) for row in rows]
    Path('oracle',key+'-retries.json').write_text(json.dumps(answers,indent=2)+'\n')
    print(verify(rows,key+'-'))
