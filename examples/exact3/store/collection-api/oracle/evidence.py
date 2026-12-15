from index import rows,s
from suites import digest,suites,verify
import os,json,re,platform
from pathlib import Path
from collections import Counter

def get(p):
    return (s/p).read_text()

def one(key,p):
    return int(re.search(key,get(p))[1])

checks={}
for target in ["native64","wasm32","wide_native64","wide_wasm32"]:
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

harvested=Counter()
required=Counter()
seen=set()
for op,b in rows():
    harvested[op]+=1
    if 40<=op<=52 or b not in seen:required[op]+=1
    seen.add(b)
runs={}
replayed=Counter()
for name in suites:
    counts=json.loads(get(name+'.json'))
    runs[name]=dict(tests=verify(name),sha256=digest(s/(name+'.lsrk')),vectors=sum(counts.values()))
    replayed.update({int(k):v for k,v in counts.items()})
assert not replayed-required, replayed-required
native=one(r'(\d+) native vectors','build.log')
wasm=one(r'(\d+) Wasm vectors','build.log')
assert native==wasm==sum(harvested.values())
stock=sum(map(int,re.findall(r'(\d+) passed;',get("stock.log"))))
assert stock==api
other={key:one(r'(\d+) '+key,'build.log') for key in
       ['rollback pairs','field digests','SHA-256 IDs','numeric conversions','structural packets']}
other_commands=['python3 oracle/'+p+'.py' for p in ['replay','packets','traces','large','lexemes','oversize','pages','limit','retained']]
commands=['source oracle/stock.sh','source oracle/harvest.sh',*other_commands,'python3 oracle/suites.py',
          *['laser test '+name+'.lsrk --target=native64' for name in suites],'python3 oracle/mutate.py']
evidence=dict(rust_pin="fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f",
    compiler_pin=(Path(os.environ["KPORT"])/'compiler-pin').read_text().strip(),
    host=platform.platform(),rungs={
    1:dict(commands=["source oracle/check.sh","laser verify --lean","laser build --release --lean","node oracle/wasm.js"],
           lean=checks,wasm_tests=one(r'(\d+) Wasm tests','build.log'),module_sha256=digest(s/'collection.lsrk')),
    2:dict(commands=commands,native_vectors=native,wasm_vectors=wasm,stock=stock,extra_native=other,
           harvested=harvested,required=required,distinct_replayed=replayed,missing_three_arm=required-replayed,
           vector_sha256=digest(s/'vectors'),suites=runs,
           three_arm_tests=sum(r['tests'] for r in runs.values()),
           mutations=one(r'(\d+) mutants killed','mutations.log')),
    3:dict(commands=["source oracle/adapter/run.sh",
      "cargo test --release --offline --locked --no-fail-fast -p exact-collection-api -p exact-collection"],
      integrated=["digest_id","number::convert","Descriptor::validate_owners","DescriptorError::fmt",
                  "Record::validate","shape_digest_by_field_number","validate_permanent_field_numbers",
                  "field_key","origin::collection_id"],
      api_passed=api,dependent_passed=dep,ignored=ignored)})
Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
