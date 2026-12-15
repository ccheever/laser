from index import rows,s
from suites import digest,suites,verify
import os,json,re,platform,csv,subprocess
from pathlib import Path
from collections import Counter

def get(p):
    return (s/p).read_text()

def one(key,p):
    return int(re.search(key,get(p))[1])

root=Path(os.environ['RUST_TREE'])
# The supplied inventory counts the final empty segment after a newline.
pinned={str(p.relative_to(root)):len(p.read_bytes().split(b'\n'))
        for p in (root/'store/collection-api').rglob('*.rs')}
with open('coverage.csv') as table:
    coverage=list(csv.DictReader(table))
assert len(coverage)==len(pinned)==22
assert {r['rust_path']:int(r['rust_lines']) for r in coverage}==pinned
assert all(Path(p).is_file() for r in coverage for p in r['k_paths'].split())
assert all(len(p.read_bytes().splitlines())<=1500 for p in Path('.').rglob('*.lsrk'))
owner_faults=['keeps_first_error','does_not_publish_primary']
for i,case in enumerate(owner_faults):
    assert f'FAIL test_ca_lease_failure_{case}:' in get(f'owner_fault{i}.log')
work_faults={"linear":[64,512,4096],"unsplit":[512,4096]}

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
for target in ["native","Wasm"]:
    assert re.findall(r'(\d+) '+target+' vectors',get('build.log'))==[str(native)]*2
assert required==replayed
assert get('work.log').splitlines()==["linear 3 witnesses rejected","unsplit 2 witnesses rejected"]
stock=sum(map(int,re.findall(r'(\d+) passed;',get("stock.log"))))
assert stock==api
other={key:one(r'(\d+) '+key,'build.log') for key in
       ['rollback pairs','field digests','SHA-256 IDs','numeric conversions','structural packets']}
other_commands=['python3 oracle/'+p+'.py' for p in ['replay','packets','traces','large','lexemes','oversize','pages','limit','retained']]
commands=['source oracle/stock.sh','source oracle/harvest.sh',*other_commands,'python3 oracle/suites.py','python3 oracle/owner.py',
          *['laser test '+name+'.lsrk --target=native64 --pilot-fuel 200000000' for name in suites],'python3 oracle/mutate.py','python3 oracle/ordered_seeds.py']
audit=json.loads(get('audit/summary.json'))
assert all(r['result']=='refused' for file in audit['results'].values() for r in file)
commands+=['gzip -dc oracle/vectors.gz | cmp - "$S/vectors"', 'cmp oracle/witness.lsrk "$S/witness.lsrk"',
           'python3 oracle/audit.py', 'kmutate FILE --root . --run "python3 oracle/audit.py" --max 1 --seed 1 --jobs 1 --timeout 600']
evidence=dict(rust_pin=os.environ["EXACT3_PIN"],
    compiler_pin=os.environ["CA_PIN"],
    rustc=subprocess.check_output(["rustc","-V"],text=True).strip(),
    host=platform.platform(),rungs={
    1:dict(commands=["source oracle/check.sh","laser verify --lean","laser build --release --lean","node oracle/wasm.js"],
           lean=checks,wasm_tests=one(r'(\d+) Wasm tests','build.log'),module_sha256=digest(s/'collection.lsrk'),wide_module_sha256=digest(s/'wide.lsrk')),
    2:dict(commands=commands,native_vectors=native,wasm_vectors=wasm,stock=stock,extra_native=other,
           harvested=harvested,required=required,distinct_replayed=replayed,missing_three_arm=required-replayed,
           vector_sha256=digest(s/'vectors'),suites=runs,
           three_arm_tests=sum(r['tests'] for r in runs.values())+verify('owner'),
           audit=audit,extra_rust_vectors=Path('oracle/witness.lsrk').read_text().count('pub fn test_ca_'),
           owner_tests=verify('owner'),owner_sha256=digest(s/'owner.lsrk'),
           mutations=one(r'(\d+) mutants killed','mutations.log')+len(owner_faults)+len(work_faults),
           work_seed_sizes=work_faults,lease_seeds=owner_faults,
           replay_notes=["Stateless identical input and answer pairs share one run.",
             "Public origin traces replay continuously. The 4 MiB test uses the wide K module.",
             "Pilot, native and Wasm retain both complete private histories, including all 8000 rows.",
             "Suite test counts include shared K tests in each compiled module."]),
    3:dict(commands=["source oracle/adapter/run.sh",
      "cargo test --release --offline --locked --no-fail-fast -p exact-collection-api -p exact-collection"],
      integrated=["digest_id","number::convert","Descriptor::validate_owners","DescriptorError::fmt",
                  "Record::validate","shape_digest_by_field_number","validate_permanent_field_numbers",
                  "field_key","origin::collection_id"],
      api_passed=api,dependent_passed=dep,ignored=ignored)})
Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
