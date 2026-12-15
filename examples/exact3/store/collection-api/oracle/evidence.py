from index import rows,s
import os,json,re,platform,hashlib
from pathlib import Path
from collections import Counter
get=lambda p:(s/p).read_text()
def one(key,p):
    return int(re.search(key,get(p))[1])
checks={}
for target in ['native64','wasm32']:
    j=json.loads(get(target+'.json'))
    assert j['ok'] and j['lean_certify_ok'] and j['verification_mode']=='lean4'
    approved=j['lean_approved_sites']
    checks[target]=dict(approved=approved,residual=j['lean_total_sites']-approved,functions=j['total_fns'])
api=dep=ignored=0
for line in get("adapter.log").splitlines():
    if "Running " in line or "Doc-tests " in line:
        is_api="exact_collection_api" in line or "exact-collection-api/" in line
    if line.startswith("test result:"):
        assert "test result: ok." in line
        passed=int(line.split()[3])
        if is_api: api+=passed
        else: dep+=passed
        ignored+=int(line.split()[7])
assert api and dep
evidence=dict(rust_pin="fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f",
    compiler_pin=(Path(os.environ["KPORT"])/'compiler-pin').read_text().strip(),
    host=platform.platform(),rungs={
    1:dict(commands=["source oracle/check.sh","laser verify --lean","laser build --release --lean","node oracle/wasm.js"],
           lean=checks,wasm_tests=one(r'(\d+) Wasm tests','build.log')),
    2:dict(commands=["source oracle/stock.sh","source oracle/harvest.sh","python3 oracle/replay.py","laser test replay.lsrk --target=native64","python3 oracle/mutate.py"],
           native_vectors=one(r'(\d+) native vectors','build.log'),stock=sum(map(int,re.findall(r'(\d+) passed;',get("stock.log")))),
           harvested=Counter(op for op,_ in rows()),distinct_replayed=json.loads(get("replay.json")),
           vector_sha256=hashlib.sha256((s/'vectors').read_bytes()).hexdigest(),
           three_arm_tests=one(r': (\d+)/\d+ passed','replay.log'),
           mutations=one(r'(\d+) mutants killed','mutations.log')),
    3:dict(commands=["source oracle/adapter/run.sh",
      "cargo test --release --offline --locked --no-fail-fast -p exact-collection-api -p exact-collection"],
      integrated=["digest_id","number::convert","Descriptor::validate_owners"],api_passed=api,dependent_passed=dep,ignored=ignored)})
Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
