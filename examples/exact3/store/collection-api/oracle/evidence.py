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
evidence=dict(rust_pin="fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f",
    compiler_pin=(Path(os.environ["KPORT"])/'compiler-pin').read_text().strip(),
    host=platform.platform(),rungs={
    1:dict(commands=["source oracle/check.sh","laser verify --lean","laser build --release --lean","node oracle/wasm.js"],
           lean=checks,wasm_tests=one(r'(\d+) Wasm tests','build.log')),
    2:dict(commands=["source oracle/stock.sh","source oracle/harvest.sh","python3 oracle/replay.py","laser test replay.lsrk --target=native64","python3 oracle/mutate.py"],
           stock=sum(map(int,re.findall(r'(\d+) passed;',get("stock.log")))),
           harvested=Counter(op for op,_ in rows()),distinct_replayed=json.loads(get("replay.json")),
           vector_sha256=hashlib.sha256((s/'vectors').read_bytes()).hexdigest(),
           three_arm_tests=one(r': (\d+)/\d+ passed','replay.log'),
           mutations=one(r'(\d+) mutants killed','mutations.log')),
    3:dict(commands=[],integrated=False)})
Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
