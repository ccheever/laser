from index import rows,s
from audit import RUN
import shlex
from suites import digest,suites,verify
import os,json,re,platform,csv,subprocess
from pathlib import Path
from collections import Counter

def get(p):
    return (s/p).read_text()

def one(key,p):
    return int(re.search(key,get(p))[1])

root=Path(os.environ['RUST_TREE'])
# Match wc -l, including files without a final newline.
pinned={str(p.relative_to(root)):p.read_bytes().count(b'\n')
        for p in (root/'store/collection-api').rglob('*.rs')}
with open('coverage.csv') as table:
    coverage=list(csv.DictReader(table))
assert coverage and len(coverage)==len(pinned)
assert all(r['status']=='replayed' for r in coverage if r['kind']=='test')
for path in Path('../..').rglob('coverage.csv'):
    if path.resolve()==Path('coverage.csv').resolve():continue
    with path.open() as table:
        assert not any(row.get('rust_path') in pinned for row in csv.DictReader(table)),path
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
       ['Unicode scalars','rollback pairs','field digests','SHA-256 IDs','numeric conversions','structural packets']}
build=get('build.log')
typed=[]
for n,kind,success in re.findall(r'(\d+) typed inputs kind (\d+) accepted (\d+)',build):
    typed.append(dict(kind=int(kind),inputs=int(n),accepted=int(success)))
assert Counter(x['kind'] for x in typed)==Counter([*range(1,44),39])
packets=[]
for n,tag,a,b in re.findall(r'(\d+) generated packets tag (\d+) accepted (\d+) (\d+)',build):
    packets.append(dict(tag=int(tag),inputs=int(n),structural=int(a),checked=int(b)))
assert sorted(x['tag'] for x in packets)==list(range(1,11))
for run in typed+packets:
    assert run['inputs']>=1_000_000
    for k in ('accepted','checked','structural'):
        if k in run:assert 0<run[k]<run['inputs']
layout=re.search(r'(\d+) layouts and fills accepted (\d+) paged (\d+) filled (\d+)',build)
layouts=dict(zip(['inputs','readable','paged','filled'],map(int,layout.groups())))
decimal=one(r'(\d+) generated decimal inputs per scalar','build.log')
views=int(get('views.count'))
assert min(views,layouts['inputs'],decimal)>=1_000_000
assert all(0<layouts[k]<layouts['inputs'] for k in ['readable','paged','filled'])
entries=json.loads(get('entries.json'))
bypasses=json.loads(get('bypass.json'))
assert entries==sorted(bypasses)==Path('oracle/adapter/entries.txt').read_text().splitlines()
assert entries and set(bypasses.values())<={'mismatch','failed'}
sites=json.loads(get('sites.json'))
site_skips=json.loads(get('site-bypass.json'))
assert sites==sorted(site_skips)==Path('oracle/adapter/sites.txt').read_text().splitlines()
assert sites and set(site_skips.values())<={'mismatch','failed'}
assert {name.split(':')[2] for name in sites}==set(entries)
fallback=json.loads(get('fallback.json'))
assert fallback['entry']!='survived' and fallback['site']=='survived'
reviewed=json.loads(get('reviewer/results.json'))
for name,seed in reviewed.items():
    assert 'FAIL '+seed['rejected_by']+':' in get('reviewer/'+name+'.log')
wasm_tests=list(map(int,re.findall(r'(\d+) Wasm tests',build)))
assert len(wasm_tests)==2 and all(wasm_tests)
other_commands=['python3 oracle/'+p+'.py' for p in ['replay','packets','traces','large','lexemes','oversize','pages','limit','retained']]
commands=['rustc -O oracle/unicode.rs -o "$S/unicode"', '"$S/unicode" > "$S/unicode.table"',
          'source oracle/stock.sh','source oracle/harvest.sh',*other_commands,'python3 oracle/preflight.py','python3 oracle/suites.py','python3 oracle/owner.py','python3 oracle/reviewer.py',
          *['laser test '+name+'.lsrk --target=native64 --pilot-fuel 200000000' for name in suites],'python3 oracle/mutate.py','python3 oracle/ordered_seeds.py']
audit=json.loads(get('audit/summary.json'))
assert set(audit['results'])=={p.name for p in Path('.').glob('*.lsrk') if not p.stem.endswith('_tests')}
audit['counts']=Counter(r['result'] for file in audit['results'].values() for r in file)
assert set(audit['counts'])<={'refused','equivalent'}
commands+=['gzip -dc oracle/vectors.gz | cmp - "$S/vectors"', 'cmp oracle/witness.lsrk "$S/witness.lsrk"', 'cmp oracle/guards/source.lsrk "$S/served.lsrk"',
           'python3 oracle/audit.py', 'kmutate FILE --root . --run '+shlex.quote(RUN)+' --max 2 --seed 1 --jobs 1 --timeout 600']
evidence=dict(rust_pin=os.environ["EXACT3_PIN"],
    compiler_pin=os.environ["CA_PIN"],
    rustc=subprocess.check_output(["rustc","-V"],text=True).strip(),
    host=platform.platform(),stack_kib=get('stack-kib').strip(),snapshots=json.loads(get('snapshots.json')),
    coverage=dict(files=len(coverage),lines=sum(pinned.values()),by_status=Counter(r['status'] for r in coverage),
                  by_rung=Counter(r['rung'] for r in coverage)),rungs={
    1:dict(commands=["source oracle/check.sh","laser verify --lean","laser build --release --lean","node oracle/wasm.js"],
           lean=checks,wasm_tests=wasm_tests[0],wide_wasm_tests=wasm_tests[1],module_sha256=digest(s/'collection.lsrk'),wide_module_sha256=digest(s/'wide.lsrk')),
    2:dict(commands=commands,native_vectors=native,wasm_vectors=wasm,stock=stock,extra_native=other,
           generated=dict(typed=typed,packets=packets,decimal_per_scalar=decimal,layouts=layouts),
           harvested=harvested,required=required,distinct_replayed=replayed,missing_three_arm=required-replayed,
           vector_sha256=digest(s/'vectors'),suites=runs,
           three_arm_tests=sum(r['tests'] for r in runs.values())+verify('owner'),
           audit=audit,reviewer_seeds=reviewed,
           extra_rust_vectors=sum(Path(f).read_text().count('pub fn test_ca_') for f in ('oracle/witness.lsrk','oracle/guards/source.lsrk')),
           owner_tests=verify('owner'),owner_sha256=digest(s/'owner.lsrk'),
           mutations=one(r'(\d+) mutants killed','mutations.log')+len(owner_faults)+len(work_faults),
           work_seed_sizes=work_faults,lease_seeds=owner_faults,
           replay_notes=["Stateless identical input and answer pairs share one run.",
             "Public origin traces replay continuously. The 4 MiB test uses the wide K module.",
             "Pilot, native and Wasm retain both complete private histories, including all 8000 rows.",
             "Suite test counts include shared K tests in each compiled module."]),
    3:dict(commands=["source oracle/adapter/run.sh",
      "cargo test --release --offline --locked --no-fail-fast -p exact-collection-api -p exact-collection"],
      integrated=entries,abi_bypasses=bypasses,site_bypasses=site_skips,reads_fallback=fallback,probe_command='python3 oracle/adapter/bypass.py',
      generated={name:views for name in ['Plan.convert','Plan.convert_flat','Vec<Option<Value>>::read','Option<Value>::read']},
      dependent='exact-collection',
      api_passed=api,dependent_passed=dep,ignored=ignored)})
(s/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
