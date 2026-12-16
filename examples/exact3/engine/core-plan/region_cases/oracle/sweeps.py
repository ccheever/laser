"""Bind the recorded faults to the programs that actually ran."""
import csv
import hashlib
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
PLAN = ROOT.parent


def digest(data):
    return hashlib.sha256(data).hexdigest()


def inventory():
    paths = sorted(p for root in (ROOT/'vendor',PLAN/'vendor')
                   for p in root.rglob('*') if p.is_file() and '__pycache__' not in p.parts)
    lines = ''.join(f'{digest(p.read_bytes())}  {p.relative_to(PLAN)}\n' for p in paths)
    return dict(files=len(paths),sha256=digest(lines.encode()))


def identity(stem, source):
    vector = 'page_test.lsrk' if stem=='pages' else stem+'.tsv'
    return dict(fragment_sha256=digest((HERE/(stem+'.lsrk')).read_bytes()),
                joined_tests_sha256=digest(source.encode()),
                vectors_sha256=digest((HERE/vector).read_bytes()))


def manifest(pin):
    scripts = [HERE/'mutation.py', HERE/'replay.py', HERE/'paging.py',
               PLAN/'session/oracle/source.py', PLAN/'oracle/wasm.js']
    return dict(compiler=pin,vendor=inventory(),
                scripts={str(p.relative_to(PLAN)):digest(p.read_bytes()) for p in scripts},
                report_sha256=digest((HERE/'mutations.tsv').read_bytes()),
                survivors_sha256=digest((ROOT/'mutation-survivors.tsv').read_bytes()))


def verify(pin,stem,source):
    saved = json.loads((ROOT/'mutation-evidence.json').read_text())
    run = saved['runs'][stem]
    for expected, recorded in [(manifest(pin),saved),(identity(stem,source),run)]:
        for key,value in expected.items():
            if recorded.get(key)!=value:
                raise ValueError(f'Stale mutation evidence for {stem}: {key}')
    with (HERE/'mutations.tsv').open() as f:
        rows = [r for r in csv.DictReader(f,delimiter='\t') if r['file']==stem+'.lsrk']
    counts = dict(attempted=len(rows),refused=sum(r['result']=='refused' for r in rows),
                  survived=sum(r['result']=='SURVIVED' for r in rows))
    assert rows and counts['attempted']==counts['refused']+counts['survived']
    assert all(run[k]==v for k,v in counts.items())
    return dict(**counts,joined_tests_sha256=run['joined_tests_sha256'])
