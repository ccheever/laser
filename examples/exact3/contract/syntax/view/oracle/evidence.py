"""Write evidence only after every comparison and expected rejection passed."""
from pathlib import Path
import csv, json, os, platform, re, hashlib, zlib

root=Path(__file__).resolve().parents[1]
def pin(name,key):
    if 'KPORT' in os.environ:
        return (Path(os.environ['KPORT'])/name).read_text().strip()
    return os.environ[key]
def read(path):
    return Path(path).read_text().strip()
def count(log):
    return sum(map(int,re.findall(r'test result: ok. (\d+) passed',log)))
def lines(path):
    with open(path,'rb') as f:
        return sum(1 for _ in f)
def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()
def parity(path):
    text=read(path)
    ok,n=map(int,re.search(r'(\d+)/(\d+) passed \(Native -O3 == ASan/UBSan == Pilot\)',text).groups())
    assert ok==n>0
    return ok

yes,total=map(int,re.search(r'(\d+)/(\d+) sites Lean-certified',read('verify.log')).groups())
assert f'{yes}/{total} CheckIr sites approved by Lean' in read('native.log')
assert f'LEAN {yes}/{total}' in read('wasm.log')
mutations=[]
for source in read(root/'sources.txt').splitlines():
    path=Path('mutations')/source
    rows=list(csv.DictReader(open(str(path)+'.tsv'),delimiter='\t'))
    assert len(rows)==1 and rows[0]['result']=='refused'
    parity(path.with_suffix('.baseline.log'))
    assert 'FAIL test_cs_view_' in read(path.with_suffix('.changed.log'))
    mutations.append({k:rows[0][k] for k in ('file','line','was','became')})
sites=set(map(int,re.findall(r'FAIL test_cs_view_op(\d+)_',read('changes.log'))))
assert sites==set(range(1,31)) and 'FAIL test_cs_view_extent' in read('mutant.log')
n=parity('requests.log')
traces=json.loads(read('traces.json'))
assert n==traces['requests']+5
wasm=read('wasm-test.log').splitlines()
assert int(wasm[0].split()[0])==lines('extents.txt')
assert int(wasm[1].split()[0])==traces['requests']
stock=count(read('harvest.log'))
syntax,dependent=read('integrated.log').split('Running unittests src/lib.rs',2)[1:]
assert count(syntax)==stock>0 and count(dependent)>0
rungs={
    1:dict(commands=['python3 ../oracle/join.py . lex tree members cursor view',
        'laser verify joined.lsrk --lean --target=native64',
        'laser build joined.lsrk --release --lean --target=native64 --emit-abi abi --static-lib libview.a',
        'laser build joined.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_view_end --wasm-export laser_cs_view_step --wasm-export laser_cs_view_probe'],
        approved=yes,residual=total-yes,builds=2),
    2:dict(commands=['cargo test --offline --locked -p contract-syntax',
        'cargo build --offline --locked --release -p contract-syntax','./vectors',
        'source oracle/compare.sh','python3 oracle/edges.py','node oracle/wasm.js',
        'laser test tests.lsrk','laser test requests.lsrk','laser test mutant.lsrk',
        'laser test changes.lsrk','kmutate FILE --root . --run "python3 -B oracle/trial.py" --max 1 --seed 1139'],
        harvest=read('harvest.txt'),stock_tests=stock,extent_vectors=lines('extents.txt'),
        harvested_raw=lines('stock.out'),extra_raw_and_cst=lines('expected.out'),
        additional_raw=len(zlib.decompress((root/'oracle/edges.zlib').read_bytes()).splitlines()),
        rust_without_result=json.loads(read('limits.json')),
        three_arm_checks=n+parity('parity.log'),wasm=wasm,frames=traces,
        mutations_rejected=len(mutations)+1+len(sites),extent_mutations=1,
        operation_mutations=len(sites),kmutate=mutations),
    3:dict(commands=['python3 oracle/adapter/install.py',
        'cargo test --offline --locked -p contract-syntax -p contract-validate'],
        syntax_tests=count(syntax),validate_tests=count(dependent),
        bypassed=list(row['rust_path'] for row in csv.DictReader(open(root/'coverage.csv'))))}
evidence=dict(crate='contract-syntax',group='view',
    compiler_pin=pin('compiler-pin','K_PIN'),exact3_pin=pin('exact3-pin','EXACT3_PIN'),
    host=platform.platform(), rustc=read('rustc'),rungs=rungs,
    sha256={k:digest(k) for k in ('joined.lsrk','extents.txt','inputs.bin','stock.out',
        'cases.bin','expected.out','exits.txt','calls.bin')})
(root/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
