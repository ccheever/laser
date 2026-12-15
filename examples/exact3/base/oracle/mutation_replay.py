"""Reproduce the additional kmutate evidence from three clean check workdirs."""
from concurrent.futures import ThreadPoolExecutor
import csv
import hashlib
import json
import os
from pathlib import Path as P
import subprocess as sp
import sys
import tempfile
import math_boundaries

def read(path):
    with open(path) as f:
        return list(csv.DictReader(f,delimiter='\t'))

def main():
    work=dict(zip(('base','libm','toml'),map(P,sys.argv[1:])))
    assert len(work)==3, 'supply base, scalar and TOML work directories'
    out=P(tempfile.mkdtemp(dir=os.environ['CARGO_TARGET_DIR'],prefix='mutations-'))
    print(out,flush=True)
    os.environ['TMPDIR']=str(out)
    laser=os.environ['LASER']
    math=sorted(P('libm').glob('*.lsrk'))
    probe=out/'probes.lsrk'
    probe.write_text('\n'.join(p.read_text() for p in math)+'\n'+
                     '\n'.join(math_boundaries.tests(p.stem,p.read_text()) for p in math))
    tests=json.loads(sp.check_output([laser,'test',probe,'--json']))
    assert tests['ok'] and tests['passed']==74
    sp.run([laser,'build',probe,'--target=wasm32','--lean','--release','-o',out/'probes.wasm'],check=True)
    sp.run(['node','libm/oracle/wasm.js',out/'probes.wasm','74'],check=True)
    expected=read('oracle/kmutate.tsv')
    reasons=read('mutation-survivors.tsv')
    catalog=json.loads(P('oracle/kmutate.json').read_text())
    assert len(expected)==sum(v['seeded'] for v in catalog.values())
    assert len(reasons)==sum(v['equivalent'] for v in catalog.values())
    def replay(name):
        info=catalog[name]
        path=P(name) if not name.startswith("toml/") else P("snapshot/006")/name
        assert hashlib.sha256(path.read_bytes()).hexdigest()==info['source_sha256']
        group=path.parent.name or 'base'
        ret=sp.call([sys.executable,'-B','oracle/faults.py',group,work[group],out,path.stem])
        new=read(out/(group+'-'+path.stem+'.tsv'))
        old=[r for r in expected if r['file']==name]
        assert len(new)==len(old)==info['seeded']
        assert ret==int(any(r['result']=='SURVIVED' for r in new))
        for row,ref in zip(new,old):
            assert all(row[k]==ref[k] for k in ('line','was','became','class')),name
            if row['result']!='refused':
                assert row['result']==ref['result']=='SURVIVED',row
                assert any(all(x[k]==ref[k] for k in ('file','line','was','became')) and x['reason']
                           for x in reasons),row
    workers=int(os.environ.get("MUTATION_JOBS","1"))
    with ThreadPoolExecutor(max_workers=workers) as pool:
        list(pool.map(replay,catalog))
    print('Every survivor accounted for')

if __name__=='__main__':
    main()
