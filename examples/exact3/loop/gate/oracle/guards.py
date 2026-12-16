"""Replay individual surviving edits against supplemental protocol cases."""
import csv
import hashlib
import json
from pathlib import Path
import shutil
import sys
import tempfile

import check
import sweep

result=Path('oracle/guard-result.txt')
record=Path('oracle/sweep-result.txt')
guards=Path('oracle/guards.lsrk')
raw=json.loads(record.read_text())
assert raw['digest']==sweep.digest()
digest=hashlib.sha256()
for path in [Path(__file__),record,guards]:
    digest.update(path.read_bytes())
faults=set()
with Path('mutation-survivors.tsv').open() as f:
    equivalent={(r['file'],r['line'],r['was'],r['became']) for r in csv.DictReader(f,delimiter='\t')
                if not r['reason'].startswith('Supplement')}
for file,item in raw['files'].items():
    for edit in item['survived']:
        if tuple(edit) not in equivalent:
            faults.add(tuple(edit))


def altered(file,line,old,new):
    lines=Path(file).read_text().splitlines()
    n=int(line)-1
    text=lines[n]
    match=' '+old+' ' if old in ('or','and') else old
    replacement=' '+new+' ' if old in ('or','and') else new
    assert match in text
    for i in range(len(text)):
        if text.startswith(match,i):
            lines[n]=text[:i]+replacement+text[i+len(match):]
            yield check.source().replace(Path(file).read_text(),'\n'.join(lines)+'\n')


def run():
    with tempfile.TemporaryDirectory(dir=check.work) as d:
        check.work=Path(d)
        shutil.copy('vendor/base/text.lsrk',d)
        check.tests=lambda: [Path('oracle/state.lsrk').read_text(),guards.read_text()]
        baseline=check.replay(check.source())
        report=dict(digest=digest.hexdigest(),baseline=baseline,refused=[])
        for edit in sorted(faults):
            failures=[check.replay(program,True) for program in altered(*edit)]
            assert failures
            print(edit,failures,flush=True)
            report['refused'].append([*edit,failures])
        result.write_text(json.dumps(report,indent=2)+'\n')


if sys.argv[1:]==['record']:
    run()
else:
    report=json.loads(result.read_text())
    assert report['digest']==digest.hexdigest()
    assert {tuple(r[:4]) for r in report['refused'] if r[4] and min(r[4])>0}==faults
    evidence=Path('evidence.json')
    data=json.loads(evidence.read_text())
    data['supplement']=report
    evidence.write_text(json.dumps(data,indent=2)+'\n')
