"""Write evidence only after every comparison and expected rejection passed."""
from pathlib import Path
import csv, json, os, platform, re, hashlib, zlib

root=Path(__file__).resolve().parents[1]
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
assert f'{yes}/{total} sites Lean-certified' in read('graph.verify.log')
for path in ('graph.native.log','graph.wasm.log'):
    assert f'LEAN {yes}/{total}' in read(path)
assert read('graph-test.log')==read('wasm-test.log')
generated={k:json.loads(v) for k,v in (line.split(' ',1) for line in read('generated.log').splitlines())}
assert generated['skips']==len(generated['hits'])-1
assert min(generated['hits'][1:])>=1000000
assert all(generated[k]==generated['raw'] for k in ('mixed','cst','bytes','probes'))
for k in ('invalid','errors','mixed_errors'):
    assert 0<generated[k]<generated['raw']
ledger=list(csv.DictReader(open(root/'coverage.csv')))
for row in ledger:
    src=Path(os.environ['RUST_TREE'])/row['rust_path']
    assert int(row['rust_lines'])==src.read_bytes().count(b'\n')
    assert row['kind']=='src'
    assert all((root.parent/k).is_file() for k in row['k_paths'].split())
assert len({r['rust_path'] for r in ledger})==len(ledger)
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
assert 'FAIL test_cs_view_op20_' in read('mutations/M4.log')
assert 'FAIL test_cs_view_op30_' in read('mutations/M5.log')
refused,former=map(int,re.fullmatch(r'(\d+) of (\d+) former survivors refused',read('mutations/survivors.log').splitlines()[-1]).groups())
assert refused==former>0
equivalent=len(read(root/'mutation-survivors.tsv').splitlines())-1
base_match=re.search(r': (\d+) files match (\d{3}), copied 0$',read('base.log').splitlines()[-1])
assert base_match and int(base_match[1])==4
base_snapshot=base_match[2]
scale={}
for line in read('scale.log').splitlines():
    name,size,ns,alloc,peak,rust_ns,rust_alloc,rust_peak=line.split()
    scale[name]=dict(bytes=int(size),ns=int(ns),allocated=int(alloc),peak=int(peak),
        rust_ns=int(rust_ns),rust_allocated=int(rust_alloc),rust_peak=int(rust_peak))
assert set(scale)=={'flat500','flat5000','literal1','literal250','siblings250'}
scale_defects=read('scale-defects.log').splitlines()
assert [d.split(':')[0] for d in scale_defects]==['revalidate','document-rows'],scale_defects
n=parity('requests.log')
traces=json.loads(read('traces.json'))
guards=read(root/'oracle/guards.lsrk').count('pub fn test_cs_view_')
tight=read('tight.lsrk').count('pub fn test_cs_view_')
short=read('short.lsrk').count('pub fn test_cs_view_')
assert short==traces['short_loans']>0
assert n==traces['requests']+short+guards+tight and tight>0
wasm=read('wasm-test.log').splitlines()
assert int(wasm[0].split()[0])==lines('extents.txt')
assert int(wasm[1].split()[0])==traces['requests']
stock=count(read('harvest.log'))
syntax,dependent=read('integrated.log').split('Running unittests src/lib.rs',2)[1:]
assert count(syntax)==stock>0 and count(dependent)>0
rungs={
    1:dict(commands=['python3 oracle/stage.py','python3 ../oracle/join.py . lex tree members cursor view',
        'laser verify joined.lsrk --lean --target=native64',
        'laser build joined.lsrk --release --lean --target=native64 --emit-abi abi --static-lib libview.a',
        'laser build joined.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_view_end --wasm-export laser_cs_view_step --wasm-export laser_cs_view_probe'],
        graph_commands=[line.replace('"$LASER"','laser').split(' > ')[0] for line in read(root/'check.sh').splitlines() if ' graph.lsrk ' in line],
        approved=yes,residual=total-yes,builds=4),
    2:dict(commands=['cargo test --offline --locked -p contract-syntax',
        'cargo build --offline --locked --release --message-format=json -p contract-syntax','./vectors',
        'source oracle/compare.sh','source oracle/scale.sh','python3 oracle/edges.py','node oracle/wasm.js','node oracle/wasm.js graph.wasm',
        'source oracle/generate.sh','./generate 1000000','python3 oracle/limits.py',
        'laser test tests.lsrk','laser test requests.lsrk','laser test mutant.lsrk',
        'laser test changes.lsrk','python3 -B oracle/audit.py','python3 -B oracle/survivors.py','kmutate FILE --root . --run "python3 -B oracle/trial.py" --max 1 --seed 1139'],
        harvest=read('harvest.txt'),stock_tests=stock,extent_vectors=lines('extents.txt'),
        harvested_raw=lines('stock.out'),extra_raw_and_cst=lines('expected.out'),
        additional_raw=len(zlib.decompress((root/'oracle/edges.zlib').read_bytes()).splitlines()),
        rust_without_result=json.loads(read('limits.json')),
        three_arm_checks=n+parity('parity.log'),wasm=wasm,graph_wasm=read('graph-test.log').splitlines(),frames=traces,
        boundaries=tight,short_loans=short,guard_tests=guards,generated=generated,
        base_snapshot=base_snapshot,scale=scale,scale_defects_refused=scale_defects,mutations_rejected=len(mutations)+1+len(sites)+2,extent_mutations=1,audit_mutations=2,former_survivors_refused=refused,equivalent_survivors=equivalent,
        operation_mutations=len(sites),kmutate=mutations),
    3:dict(commands=['python3 oracle/adapter/install.py',
        'cargo test --offline --locked -p contract-syntax -p contract-validate'],
        syntax_tests=count(syntax),validate_tests=count(dependent),
        bypassed=list(row['rust_path'] for row in ledger))}
evidence=dict(crate='contract-syntax',group='view',
    compiler_pin=read('compiler-pin'),exact3_pin=read('exact3-pin'),
    host=platform.platform(), rustc=read('rustc'),rungs=rungs,
    sha256={k:digest(k) for k in ('joined.lsrk','graph.lsrk','syntax_fields.lsrk','generated.log','tight.lsrk','short.lsrk','extents.txt','inputs.bin','stock.out',
        'cases.bin','expected.out','exits.txt','calls.bin')})
Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')

print('Evidence written to',Path('evidence.json').resolve())
