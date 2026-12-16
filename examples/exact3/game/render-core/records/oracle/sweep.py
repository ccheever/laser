"""Fast mutation replay against committed Rust answers. No Cargo rebuild."""
from collections import defaultdict
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

group=Path.cwd()
root=Path(os.getenv('RECORDS_CRATE',group.parent))
sys.path.insert(0,str(root/'oracle'))
from providers import index_data, pose_math
from join import sources

def suite():
    parts=[(root/'types.lsrk').read_text(),index_data(),pose_math(True,True)]
    parts.extend(p.read_text() for p in sources(group))
    parts.append((group/'oracle/replay.lsrk').read_text())
    tables=defaultdict(list)
    for line in (group/'oracle/vectors.txt').read_text().splitlines():
        name,*values=line.split()
        data=b''.join(int(v).to_bytes(4,'little') for v in values)
        assert int(values[0])==len(data)
        tables[name].append(data[4:])
    for name,rows in tables.items():
        for i in range(0,len(rows),64):
            parts.append(f'pub fn test_rc_sweep_{name}_{i}() -> bool:\n\tfacets no_gc, fuel')
            for row in rows[i:i+64]:
                literal=''.join('\\x%02x'%x for x in row)
                parts.append(f'\tif not rc_case_{name}(b"{literal}"): return false')
            parts.append('\treturn true\n')
    return re.sub('^from .*','','\n'.join(parts),flags=re.M)

def replay():
    Path('tests.lsrk').write_text(suite())
    subprocess.run([os.environ['LASER'],'build','tests.lsrk','--release','--lean','--target=wasm32',
                    '-o','tests.wasm'],check=True,stdout=subprocess.DEVNULL)
    subprocess.run(['node',root/'oracle/schedule/wasm.js'],check=True)

def digest():
    inputs=[Path(__file__),root/'oracle/schedule/wasm.js',root/'oracle/providers.py',
            root/'oracle/join.py',group/'sources.order',group/'oracle/vectors.txt']
    for sub in ['math','data']:
        inputs.extend(sorted((root/'vendor/game'/sub).rglob('*.lsrk')))
    h=hashlib.sha256(suite().encode())
    for path in inputs:
        h.update(hashlib.sha256(path.read_bytes()).digest())
    h.update((os.getenv('K_PIN') or os.environ['LASER_PIN']).encode())
    return h.hexdigest()

def sweep():
    work=Path(tempfile.mkdtemp(prefix='records-sweep.',dir=os.environ['CARGO_TARGET_DIR']))
    print('Mutation logs in',work,flush=True)
    env=dict(os.environ,RECORDS_CRATE=str(root),TMPDIR=str(work))
    cmd='if [ -f "$LANE_ROOT/lane-env.sh" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 oracle/sweep.py replay'
    sha=digest()
    for path in sources(group):
        with (work/(path.stem+'.log')).open('w') as log:
            p=subprocess.run(['kmutate',path.name,'--root','.','--max','40','--jobs','2','--run',cmd,
                              '--out',work/(path.stem+'.tsv')],env=env,stdout=log,stderr=subprocess.STDOUT)
        print(path.name,p.returncode,flush=True)
        if not (work/(path.stem+'.tsv')).exists():
            raise SystemExit((work/(path.stem+'.log')).read_text()[-1000:])
    assert sha==digest()
    results=[]
    for path in sources(group):
        with (work/(path.stem+'.tsv')).open() as f:
            results.extend(csv.DictReader(f,delimiter='\t'))
    with (group/'oracle/kmutate.tsv').open('w') as f:
        writer=csv.DictWriter(f,fieldnames=list(results[0]),delimiter='\t',lineterminator='\n')
        writer.writeheader()
        writer.writerows(results)
    (group/'oracle/sweep.sha256').write_text(sha+'\n')
    audit()

def audit():
    assert digest()==(group/'oracle/sweep.sha256').read_text().strip(), 'rerun ./check.sh sweep'
    with (group/'oracle/kmutate.tsv').open() as f:
        results=list(csv.DictReader(f,delimiter='\t'))
    with (group/'mutation-survivors.tsv').open() as f:
        reasons=list(csv.DictReader(f,delimiter='\t'))
    def key(row):
        return tuple(row[k] for k in ('file','line','was','became'))
    survivors=[key(r) for r in results if r['result']!='refused']
    assert sorted(survivors)==sorted(key(r) for r in reasons if r['reason']),survivors
    for path in sources(group):
        assert sum(r['file']==path.name for r in results)==40,path
    assert all(r['result'] in ('refused','SURVIVED') for r in results)
    print(len(results)-len(survivors),'refused,',len(survivors),'equivalent',flush=True)
    return dict(sha256=digest(),tried=len(results),equivalent=len(survivors),refused=len(results)-len(survivors))

if __name__=='__main__':
    if sys.argv[1]=='sweep': sweep()
    elif sys.argv[1]=='replay': replay()
    elif sys.argv[1]=='audit': audit()
    else: print(digest())
