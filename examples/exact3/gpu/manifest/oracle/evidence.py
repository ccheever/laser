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
def test_names(name):
    return set(re.findall(r'^test (\S+) \.\.\. ',log(name),re.M))
stock=test_names('stock')
assert stock and stock==test_names('record')==set(cases)
assert stock<=test_names('integration')
assert counts('stock')==counts('record')==[len(stock)]
manifest,unit,integration=counts('integration')
assert manifest==len(stock) and unit and integration
corruptions=int(re.search(r'(\d+) refused mutations across',log('integration')).group(1))
assert corruptions and corruptions==int(re.search(r'(\d+) refused mutations across',log('stock')).group(1))
replay=(S/'replay.lsrk').read_text()
frames=0
for literal in re.findall(r'return gm_replay\(b"([^"]+)"\)',replay):
    buf=bytes.fromhex(literal.replace('\\x',''))
    while buf:
        import struct
        op,cfg,size,status,m=struct.unpack_from('<5I',buf)
        frames+=1
        buf=buf[20+size+m:]
checkpoints=len(re.findall('^pub fn test_gm_sha_',replay,re.M))
assert checkpoints and (S/'checkpoints').stat().st_size==(checkpoints+1)*32
long_calls=log('pilot').splitlines().count('Pilot million-byte FIPS passed')
assert long_calls==sum(len(x[2])==1000000 for x in v) and frames+long_calls==n
scalars,batches=map(int,re.search(r'(\d+) Unicode scalars in (\d+) batches',log('sweep')).groups())
assert scalars==sum(not 0xd800<=i<=0xdfff for i in range(0x110000))
chunks=int(re.search(r'(\d+) chunk comparisons matched',log('chunks')).group(1))
assert chunks
generated={op:dict(accepted=int(ok),refused=int(err)) for op,ok,err in
           re.findall(r'generated op (\d+) accepted (\d+) refused (\d+)',log('sweep'))}
assert set(generated)=={'8','11','12','21','25','27','29'}
assert all(sum(c.values())>=1000000 for c in generated.values())
disabled=int(re.search(r'Disabled (\d+) K bindings',log('integration')).group(1))
skipped=int(re.search(r'test result: FAILED.*? (\d+) failed',log('skip')).group(1))
assert disabled and skipped
bridge_tests,bridge_total=map(int,re.search(r'(\d+)/(\d+) passed',log('bridge-tests')).groups())
assert bridge_tests and bridge_tests==bridge_total
assert f'{n} native vectors, 0 mismatches' in log('runner')
scale=log('scale').splitlines()
assert scale and all('Rust ' in row and 'K ' in row for row in scale)
assert f'{n} native vectors, 0 mismatches' in log('compare')
assert f'{n} forced-check vectors matched' in log('sanitize')
assert f'{n} Wasm vectors matched' in log('node')
assert 'Pilot million-byte FIPS passed' in log('pilot')
passed,total=map(int,re.search(r'(\d+)/(\d+) passed',log('replay')).groups())
assert passed==total and total==len(re.findall(r'^pub fn test_', (S/'replay.lsrk').read_text(),re.M))
mutants=Path('oracle/mutations.tsv').read_text().splitlines()
assert log('mutations').splitlines()==[m.split('\t')[0]+' refused' for m in mutants]
rows=list(csv.DictReader(open('coverage.csv')))
tree=Path(os.environ['RUST_TREE'])
files={str(p.relative_to(tree)) for p in (tree/'gpu/manifest').rglob('*.rs')}
assert len(rows)==len(files) and files=={r['rust_path'] for r in rows}
for row in rows:
    src=tree/row['rust_path']
    assert src.read_bytes().count(b'\n')==int(row['rust_lines'])
    assert all(Path(path).exists() for path in row['k_paths'].split())
    assert 0<=int(row['rung'])<=3
data={
 'crate':'exact-gpu-manifest','rust_pin':os.environ['EXACT3_PIN'],
 'compiler_pin':os.environ['GM_PIN'],'rustc':os.environ['GM_RUSTC'],
 'host':platform.platform(),'command':'./check.sh','joined_sha256':digest(S/'gm.lsrk'),
 'rungs':{
  '1':{
   'commands':['laser verify gm.lsrk --target=native64 --lean','laser build gm.lsrk --target=native64 --release --lean --emit-abi abi --static-lib libgm.a','laser build gm.lsrk --target=wasm32 --release --lean --wasm-export laser_gm_call'],
   'native64':proof('native',r'(\d+)/(\d+) CheckIr sites approved by Lean'),
   'wasm32':proof('wasm',r'LEAN (\d+)/(\d+)')},
  '2':{
   'commands':['cargo test --offline --locked --release -p exact-gpu-manifest -- --include-ignored --nocapture --test-threads=1','bash oracle/record.sh','python3 oracle/replay.py','laser test replay.lsrk','bash oracle/pilot.sh','compare','sanitize < vectors','bash oracle/scale.sh','chunks','sweep sweep','bash oracle/runner.sh','python3 oracle/mutations.py','node oracle/wasm.js'],
   'generated':generated,'chunk_comparisons':chunks,'unicode_scalars_per_message':scalars,'unicode_batches_per_message':batches,'stock_tests':len(stock),'case_calls':dict(sorted(cases.items())),'operation_counts':dict(sorted(collections.Counter(x[0] for x in v).items())),
   'vectors':n,'vector_sha256':digest(S/'vectors'),'laser_test':total,'laser_test_frames':frames,'fips_checkpoints':checkpoints,'pilot_unsplit_long_calls':long_calls,'scale_cases':len(scale),
   'native64':n,'forced_asan_ubsan':n,'wasm32':n,'mutations_refused':len(mutants)},
  '3':{'commands':['bash oracle/integrate.sh','cargo test --offline --locked --release -p exact-gpu-manifest -- --include-ignored --nocapture --test-threads=1','cargo test --offline --locked --release -p exact-gpu-bake'],
       'bridge_tests':bridge_tests,'skipped_k_control':dict(bindings_disabled=disabled,tests_failed=skipped),
       'manifest':manifest,'corruptions':corruptions,'dependent':'exact-gpu-bake','unit':unit,'integration':integration},
 }}
import tempfile
with tempfile.NamedTemporaryFile(mode='w',dir='.',delete=False) as f:
    f.write(json.dumps(data,indent=2)+'\n')
os.chmod(f.name,0o644)
os.replace(f.name,'evidence.json')
print('Rungs 1 through 3 passed')
