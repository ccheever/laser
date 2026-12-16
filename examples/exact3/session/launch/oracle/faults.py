"""Run each targeted fault against every case. Only a runtime mismatch counts."""
import json
from pathlib import Path


def rejected(run,laser,dest,source,tests):
    seeds=[('',*line.split('\t')) for line in Path('oracle/seeds.tsv').read_text().splitlines()]
    seeds.extend(line.split('\t') for line in Path('oracle/audit-seeds.tsv').read_text().splitlines())
    path=dest/'seed.lsrk'
    wasm=path.with_suffix('.wasm')
    results=[]
    for label,old,new in seeds:
        assert source.count(old)==1,(old,source.count(old))
        path.write_text(source.replace(old,new,1)+'\n'+tests)
        run(laser,'build',path,'--lean','--release','--target=wasm32','-o',wasm)
        p=run('node','oracle/wasm.js',wasm,'--results',allow=True)
        result=json.loads(p.stdout)
        assert result['tests']==tests.count('pub fn test_'),old
        names=[r['name'] for r in result['failed']]
        assert p.returncode==1 and len(set(names))>=(2 if label else 1),(label,old,names)
        results.append(dict(id=label,change=old+'\t'+new,tests=result['tests'],
                            failed=len(names),cases=names))
        print('Rejected',label or old,'by',len(names),'cases',flush=True)
    return results
