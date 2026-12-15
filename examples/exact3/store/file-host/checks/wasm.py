"""Run every core test including arena histories with compiler update 4."""
import gzip
import hashlib
import json
import os
from pathlib import Path
import re
import sys

out=Path(os.environ['CARGO_TARGET_DIR'])/'file_host_wasm_all'
out.mkdir(exist_ok=True)
os.environ['CARGO_TARGET_DIR']=str(out)
os.environ.setdefault('RUST_TREE',str(out))
sys.path.insert(0,'oracle')
import run
import replay

def check():
    raw=run.sources()
    rows=[]
    for source in ['oracle/vectors.txt','core/oracle/vectors.txt']:
        rows.extend(Path(source).read_text().splitlines())
    with gzip.open('oracle/service.txt.gz','rt') as stream:
        rows.extend(s.split(' ',1)[1] for s in stream.read().splitlines())
    code=raw+'\n'+replay.tests(rows)
    names=re.findall(r'^pub fn (test_fh_\w+)\(',code,re.M)
    assert len(set(names))==len(names)>0
    (run.work/'portable.lsrk').write_text(code)
    (run.work/'tests.json').write_text(json.dumps(names))
    result.update(vectors=len(rows),models=sum(s.startswith('model ') for s in rows),
                  sha256=hashlib.sha256(Path('types.lsrk').read_bytes()+code.encode()).hexdigest())
    assert result['models']>0
    run.run('portable',run.laser,'build','portable.lsrk','--lean','--target=wasm32')
    report=json.loads(run.run('portable','node',Path('oracle/portable.cjs').resolve()))
    assert report['passed']==len(names)
    result.update(report)
    print('Core including arena histories',len(names),'tests',len(rows),'rows')

result=run.evidence['portable']=dict(commands=[])
try:
    check()
except Exception as e:
    run.evidence['failure']=str(e)
    raise
finally:
    Path('wasm-all.json').write_text(json.dumps(run.evidence,indent=2)+'\n')
