"""Exercise the directory and ancestor sources with the fixed Rust vectors."""
import csv
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

from ledger_sweeps import inputs, checksum
import links
import mutate
import mutations


def graph(group):
    files = set(mutate.consumer_files(group))
    files.add(Path('oracle/portable.cjs'))
    files.add(Path('checks/directory_sweeps.py'))
    for path in list(files):
        if path.suffix == '.lsrk':
            files.update(links.graph(path.read_text()).values())
    return files


def sources(group):
    return [str(Path(group)/p) for p in Path(group,'join.txt').read_text().splitlines()]


def record(group):
    files = graph(group)
    key = inputs(files)
    edits = {}
    dest = Path(os.environ['CARGO_TARGET_DIR'])/'file_host_sweeps'
    dest.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory() as folder, mutations.slot():
        root = Path(folder)
        for p in files:
            (root/p).parent.mkdir(exist_ok=True, parents=True)
            shutil.copy(p, root/p)
        prefix = 'source "$LANE_ROOT/lane-env.sh" && ' if os.environ.get('LANE_ROOT') else ''
        fast = prefix+'python3 -B checks/sample.py '+group
        full = prefix+'python3 -B oracle/group.py '+group+' mutant'
        subprocess.run([os.environ.get('SHELL','/bin/bash'), '-c', fast], cwd=root, check=True)
        for name in sources(group):
            out = dest/(group+'-'+Path(name).stem+'.tsv')
            out.unlink(missing_ok=True)
            status = subprocess.run(['kmutate',name,'--root','.','--max','40','--jobs','1',
                                     '--fast',fast,'--run',full,'--out',out],cwd=root)
            assert status.returncode in (0,1) and out.is_file(), name
            with out.open() as stream:
                rows = list(csv.DictReader(stream,delimiter='\t'))
            assert 0 < len(rows) <= 40 and all(r['file']==name for r in rows)
            assert all(r['result'] in ('refused','SURVIVED') for r in rows)
            edits[name] = [[int(r['line']),r['was'],r['became'],r['result']] for r in rows]
    assert key == inputs(files)
    import run
    result = dict(compiler_pin=run.pin,compiler_sha256=run.evidence['compiler_sha256'],
                  inputs=key,results=edits,sha256=checksum(key,edits))
    Path('checks',group+'-sweep.json').write_text(json.dumps(result,indent=2)+'\n')


def verify(group):
    record = json.loads(Path('checks',group+'-sweep.json').read_text())
    evidence = json.loads(Path(group,'evidence.json').read_text())
    if record['compiler_sha256'] != evidence['compiler_sha256']:
        print('Independent sweep belongs to another compiler',group)
        return
    assert not evidence['compiler_pin'] or record['compiler_pin']==evidence['compiler_pin']
    key = inputs(graph(group))
    edits = record['results']
    assert key == record['inputs'] and record['sha256']==checksum(key,edits)
    assert set(edits) == set(sources(group))
    known = set()
    for path in (Path(group,'mutation-survivors.tsv'),Path('checks/mutation-survivors.tsv')):
        if path.exists():
            with path.open() as stream:
                for row in csv.DictReader(stream,delimiter='\t'):
                    if row['equivalence'].strip():
                        known.add(tuple(row[k] for k in ('file','line','was','became')))
    survived = []
    total = 0
    for name, rows in edits.items():
        assert 0 < len(rows) <= 40
        for line,was,became,result in rows:
            assert result in ('refused','SURVIVED')
            if result=='SURVIVED':
                survived.append((name,str(line),was,became))
            total += 1
    assert not set(survived)-known, set(survived)-known
    print(group,'sweep',total-len(survived),'refused of',total)


if __name__=='__main__':
    group = sys.argv[1]
    assert group in ('identity','native')
    if sys.argv[2:]==['record']:
        record(group)
    verify(group)
