"""Require parity and a successful process for every generated test."""
from check import D
from concurrent.futures import ThreadPoolExecutor
import hashlib, json, os, re, subprocess

def test(shard):
    path=D/shard['file']
    assert hashlib.sha256(path.read_bytes()).hexdigest()==shard['sha256']
    cmd=[os.environ['LASER'],'test',str(path)]
    log=path.with_suffix('.log')
    with log.open('w') as out:
        result=subprocess.run(cmd,stdout=out,stderr=subprocess.STDOUT)
    txt=log.read_text()
    n=shard['tests']
    ok=result.returncode==0 and f': {n}/{n} passed (Native -O3 == ASan/UBSan == Pilot)' in txt
    if not ok:print('error',path.name,txt[-650:],flush=True)
    print(path.name,'passed' if ok else 'failed',n,flush=True)
    return dict(command='laser test '+path.name,exit=result.returncode,passed=n if ok else 0,
                expected=n,sha256=shard['sha256'])

manifest=json.loads((D/'manifest.json').read_text())
with ThreadPoolExecutor(max_workers=4) as pool:
    results=list(pool.map(test,manifest['shards']))
(D/'pilot-results.json').write_text(json.dumps(results,indent=2)+'\n')
passed=sum(x['passed'] for x in results)
print('3-arm',passed,'of',manifest['tests'],'batches in',len(results),'shards')
if passed!=manifest['tests']:raise SystemExit(1)
