"""Run kmutate on an exact staging tree, or check recorded provenance offline."""
import csv
import hashlib
import json
import os
from pathlib import Path
import random
import runpy
import shutil
import subprocess
import sys
import tempfile

import join

root = Path(__file__).resolve().parents[1]
output = root/'oracle/failures'
target = Path(os.environ['CARGO_TARGET_DIR'])/'session-mutations'
modules = [name for name in (root/'order').read_text().split() if name != 'imports']
columns = 'file line class was became result seconds source compiler implementation_sha256 mutated_sha256 vectors_sha256 scripts_sha256 shared_sha256'.split()
scripts = 'fast.py pilot.py pilot.rs join.py sweep.py mutate.sh replay.sh wasm.py wasm.js'.split()
vectors = 'state observe_vectors session_vectors private limits cache_limits callbacks ownership contracts'.split()


def digest(data):
    return hashlib.sha256(data).hexdigest()


def stage(dst):
    (dst/'oracle').mkdir()
    for path in [*root.glob('*.lsrk'),root/'order',root/'../paths/root.lsrk',root/'../shared.lsrk',*(root/'vendor/base').glob('*.lsrk')]:
        shutil.copyfile(path,dst/path.name)
    join.stage(root,dst)
    for name in scripts+[v+'.lsrk' for v in vectors]:
        shutil.copyfile(root/'oracle'/name,dst/'oracle'/name)
    hashes={}
    for path in sorted(dst.rglob('*')):
        if not path.is_file():
            continue
        group='shared'
        if path.parent.name=='oracle':
            group='vectors' if path.suffix=='.lsrk' else 'scripts'
        hashes.setdefault(group,{})[str(path.relative_to(dst))]=digest(path.read_bytes())
    return hashes


def keys(hashes, name):
    return [os.environ['K_PIN'],hashes['shared'][name+'.lsrk'],
            *(digest(json.dumps(hashes[k],sort_keys=True).encode()) for k in ('vectors','scripts','shared'))]


def variants(name):
    src=(root/(name+'.lsrk')).read_text()
    faults=runpy.run_path(shutil.which('kmutate'))['faults'](src)
    rng=random.Random(1)
    chosen=[]
    for kind in (1,2,3):
        batch=[f for f in faults if f[0]==kind]
        rng.shuffle(batch)
        chosen.extend(batch)
    for kind,a,b,value in sorted(chosen[:40],key=lambda f:src.count('\n',0,f[1])):
        yield [name+'.lsrk',str(1+src.count('\n',0,a)),str(kind),src[a:b].strip(),value.strip() or '(removed)'],digest((src[:a]+value+src[b:]).encode())


def run(name, dst, hashes):
    out=target/(name+'.tsv')
    raw=target/(name+'.raw')
    if out.exists() and json.loads((target/(name+'.json')).read_text())==keys(hashes,name):
        print(name,'cached')
        return
    raw.unlink(missing_ok=True)
    env=dict(os.environ,TMPDIR=str(target),SESSION_MODULE=name)
    result=subprocess.run(['kmutate',name+'.lsrk','--root','.', '--seed','1','--max','40','--jobs','2',
                           '--fast','python3 oracle/fast.py','--run','bash oracle/replay.sh','--out',raw],
                          cwd=dst,env=env)
    assert result.returncode in [0,1] and raw.exists(),name
    with raw.open() as f:
        rows=list(csv.reader(f,delimiter='\t'))[1:]
    expected=list(variants(name))
    assert len(rows)==len(expected)>0
    pin,original,*context=keys(hashes,name)
    for row,(identity,mutant) in zip(rows,expected):
        assert row[:5]==identity and row[5] in ('SURVIVED','refused'),row
        row.extend([pin,original,mutant,*context])
    with out.open('w') as f:
        csv.writer(f,delimiter='\t',lineterminator='\n').writerows(rows)
    (target/(name+'.json')).write_text(json.dumps(keys(hashes,name)))


def publish(hashes):
    first='cache cache_paths callbacks cx observe path_order retained session'.split()
    for filename,group in [('mutations',first),('ownership-mutations',[n for n in modules if n not in first])]:
        records=[]
        for name in sorted(group):
            assert json.loads((target/(name+'.json')).read_text())==keys(hashes,name),name
            records.append((target/(name+'.tsv')).read_text())
        (output/(filename+'.tsv')).write_text('\t'.join(columns)+'\n'+''.join(records))
    (output/'mutation-inputs.json').write_text(json.dumps(hashes,indent=2,sort_keys=True)+'\n')


def verify():
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as d:
        hashes=stage(Path(d))
    assert hashes==json.loads((output/'mutation-inputs.json').read_text()),'mutation inputs changed'
    rows=[]
    for filename in ['mutations','ownership-mutations']:
        with (output/(filename+'.tsv')).open() as f:
            header,*group=csv.reader(f,delimiter='\t')
        assert header==columns
        rows.extend(group)
    assert {r[0] for r in rows}=={name+'.lsrk' for name in modules}
    for row in rows:
        name=Path(row[0]).stem
        assert row[8:10]+row[11:]==keys(hashes,name),row[:4]
        assert row[5] in ['refused','SURVIVED'] and len(row[10])==64
    with (root/'mutation-survivors.tsv').open() as f:
        reasons=list(csv.reader(f,delimiter='\t'))[1:]
    survived=[r[:2]+r[3:5] for r in rows if r[5]=='SURVIVED']
    assert sorted(survived)==sorted(r[:4] for r in reasons if r[4].strip())
    return dict(files=len(modules),sampled=len(rows),refused=len(rows)-len(survived),survived=len(survived))


if __name__=='__main__':
    target.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=target) as temp:
        dst=Path(temp)
        hashes=stage(dst)
        for name in sys.argv[1:] or modules:
            assert name in modules
            run(name,dst,hashes)
        if not sys.argv[1:]:
            publish(hashes)
