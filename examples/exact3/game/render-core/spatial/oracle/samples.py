"""Verify the original pinned sweeps and run new per-table samples."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import sweep
import rowcheck
import linked

root=Path.cwd().parent
here=Path('oracle')
record=here/'sweeps.json'
cache=json.loads(record.read_text())
files=Path('sources.order').read_text().split()
original=files[:files.index('bands.lsrk')]
pin=os.environ['K_PIN']
work=Path(tempfile.mkdtemp(dir=os.environ['CARGO_TARGET_DIR'],prefix='spatial_sample.'))
os.environ.update(TMPDIR=str(work),RC_SPATIAL_PARENT=str(root))
print('Samples in',work,flush=True)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def proof(name):
    # Freeze a result for its unit, providers, compiler and actual tests.
    # A later consumer added to sources.order does not invalidate a provider.
    files=[Path(name),root/'types.lsrk',root/'storage/endpoints.lsrk',here/'sweep.py',
           root/'oracle/providers.py',root/'oracle/schedule/wasm.js',root/'oracle/test_report.py']
    if name=='planes.lsrk':
        files.extend([here/'planecheck.py',here/'plane_tests.lsrk',here/'replay.lsrk'])
        vectors=[line for line in (here/'vectors.txt').read_text().splitlines() if line.startswith('clip ')]
    elif name in original:
        files.extend([root/'oracle/group.py',here/'replay.lsrk',here/'vectors.txt'])
        vectors=[]
    else:
        files.extend([here/'rowcheck.py',here/(name[:-5]+'_tests.lsrk')])
        vectors=rowcheck.vectors() if name=='bands.lsrk' else []
    if name=='subscribers.lsrk':
        files.extend([here/'subcheck.py',here/'linked.py',root/'shared/registered.lsrk',
                      root/'oracle/join.py',Path('arrivals.lsrk'),Path('sync.lsrk'),Path('store.lsrk')])
    if name=='routes.lsrk':
        files.extend([here/'routecheck.py',here/'linked.py',root/'shared/registered.lsrk',
                      root/'oracle/join.py',Path('store.lsrk'),Path('bounds.lsrk')])
    return dict(compiler=pin,math=digest(sweep.pose_math(True).encode()),
                vectors=digest('\n'.join(vectors).encode()),
                files={str(p.resolve().relative_to(root)):digest(p.read_bytes()) for p in files})


def main():
    assert linked.supplied(sweep.text())==linked.source(Path.cwd())
    for name in files:
        if sys.argv[1:] and name not in sys.argv[1:]: continue
        proof_key=proof(name)
        report=here/'sweeps'/(name+'.tsv')
        if report.exists() and cache.get(name)==[proof_key,digest(report.read_bytes())]:
            print(name,'verified sample',pin,flush=True)
            continue
        source='source "$LANE_ROOT/lane-env.sh" && ' if os.environ.get('LANE_ROOT') else ''
        if name=='planes.lsrk':
            fast=source+'python3 oracle/planecheck.py fast'
            confirm=source+'python3 oracle/planecheck.py native'
        elif name=='subscribers.lsrk':
            fast=source+'python3 oracle/subcheck.py fast'
            confirm=source+'python3 oracle/subcheck.py native'
        elif name=='routes.lsrk':
            fast=source+'python3 oracle/routecheck.py fast'
            confirm=source+'python3 oracle/routecheck.py native'
        elif name in original:
            fast=source+'python3 oracle/linked.py replay'
            confirm=source+'python3 oracle/verify_sweeps.py edges'
        else:
            fast=source+'python3 oracle/rowcheck.py fast '+name
            confirm=source+'python3 oracle/rowcheck.py native '+name
        tmp=work/report.name
        proc=subprocess.run(['kmutate',name,'--root','.', '--fast',fast,'--run',confirm,
                             '--max','40','--jobs','2','--out',str(tmp)],
                            text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        print(name,proc.returncode,proc.stdout,flush=True)
        if not tmp.is_file() or proc.returncode not in (0,1):
            raise SystemExit(proc.stdout)
        report.write_bytes(tmp.read_bytes())
        cache[name]=[proof_key,digest(report.read_bytes())]
        record.write_text(json.dumps(cache,sort_keys=True,indent=2)+'\n')


if __name__=='__main__': main()
