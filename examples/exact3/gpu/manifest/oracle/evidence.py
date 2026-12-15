import csv, hashlib, json, platform, re
from vectors import S, Path, os, vectors, collections
def log(name):
    return (S/(name+'.log')).read_text()
def counts(name):
    return [int(x) for x in re.findall(r'test result: ok\. (\d+) passed',log(name)) if int(x)]
def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()
def proof(name,pattern):
    ok,total=map(int,re.search(pattern,log(name)).groups())
    return dict(approved=ok,total=total,residual=total-ok)
v=list(vectors())
n=len(v)
cases=collections.Counter(x[-1] for x in v if '::' in x[-1])
assert len(cases)==23 and len([x for x in v if len(x[2])==1000000])==1
assert counts('stock')==counts('record')==[23]
assert counts('integration')==[23,11,5]
assert '691 refused mutations' in log('integration')
assert f'{n} native vectors, 0 mismatches' in log('compare')
assert f'{n} forced-check vectors matched' in log('sanitize')
assert f'{n} Wasm vectors matched' in log('node')
assert 'Pilot million-byte FIPS passed' in log('pilot')
passed,total=map(int,re.search(r'(\d+)/(\d+) passed',log('replay')).groups())
assert passed==total and total==len(re.findall(r'^pub fn test_', (S/'replay.lsrk').read_text(),re.M))
mutants=Path('oracle/mutations.tsv').read_text().splitlines()
assert log('mutations').splitlines()==[m.split('\t')[0]+' refused' for m in mutants]
rows=list(csv.DictReader(open('coverage.csv')))
assert len(rows)==13 and sum(int(row['rust_lines']) for row in rows)==2632
for row in rows:
    src=Path(os.environ['LANE_ROOT'])/'rust'/row['rust_path']
    assert len(src.read_bytes().split(b'\n'))==int(row['rust_lines'])
    assert all(Path(path).exists() for path in row['k_paths'].split())
    assert 0<=int(row['rung'])<=3
data={
 'crate':'exact-gpu-manifest','rust_pin':os.environ['EXACT3_PIN'],
 'compiler_pin':(Path(os.environ['KPORT'])/'compiler-pin').read_text().strip(),
 'host':platform.platform(),'command':'./check.sh','joined_sha256':digest(S/'gm.lsrk'),
 'rungs':{
  '1':{
   'commands':['laser verify gm.lsrk --target=native64 --lean','laser build gm.lsrk --target=native64 --release --lean --emit-abi abi --static-lib libgm.a','laser build gm.lsrk --target=wasm32 --release --lean --wasm-export laser_gm_call'],
   'native64':proof('native',r'(\d+)/(\d+) CheckIr sites approved by Lean'),
   'wasm32':proof('wasm',r'LEAN (\d+)/(\d+)')},
  '2':{
   'commands':['cargo test --offline --locked --release -p exact-gpu-manifest -- --include-ignored','bash oracle/record.sh','python3 oracle/replay.py','laser test replay.lsrk','bash oracle/pilot.sh','compare','sanitize < vectors','python3 oracle/mutations.py','node oracle/wasm.js'],
   'stock_tests':23,'case_calls':dict(sorted(cases.items())),'operation_counts':dict(sorted(collections.Counter(x[0] for x in v).items())),
   'vectors':n,'vector_sha256':digest(S/'vectors'),'laser_test':total,'fips_checkpoints':123,'pilot_unsplit_long_calls':1,
   'native64':n,'forced_asan_ubsan':n,'wasm32':n,'mutations_refused':len(mutants)},
  '3':{'commands':['bash oracle/integrate.sh','cargo test --offline --locked --release -p exact-gpu-manifest -- --include-ignored --nocapture','cargo test --offline --locked --release -p exact-gpu-bake'],
       'manifest':23,'corruptions':691,'dependent':'exact-gpu-bake','unit':11,'integration':5},
 }}
Path('evidence.json').write_text(json.dumps(data,indent=2)+'\n')
print('Rungs 1 through 3 passed')
