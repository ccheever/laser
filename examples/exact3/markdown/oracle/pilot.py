"""Require parity and a successful process for every generated test."""
from check import D
from concurrent.futures import ThreadPoolExecutor
import hashlib, json, os
from parity import test_file

def test(shard):
    path=D/shard['file']
    assert hashlib.sha256(path.read_bytes()).hexdigest()==shard['sha256']
    n=test_file(path)
    if n!=shard['tests']:raise ValueError(path)
    print(path.name,'passed',n,flush=True)
    return dict(command='laser test '+path.name+' --native-timeout-ms 3600000 --json',exit=0,passed=n,
                expected=n,sha256=shard['sha256'])

manifest=json.loads((D/'manifest.json').read_text())
with ThreadPoolExecutor(max_workers=min(4,int(os.environ.get("MD_PILOT_JOBS","4")))) as pool:
    results=list(pool.map(test,manifest['shards']))
(D/'pilot-results.json').write_text(json.dumps(results,indent=2)+'\n')
passed=sum(x['passed'] for x in results)
print('3-arm',passed,'of',manifest['tests'],'batches in',len(results),'shards')
if passed!=manifest['tests']:raise SystemExit(1)
