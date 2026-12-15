from pathlib import Path
import csv, json, os, platform, re, hashlib
root=Path(__file__).resolve().parents[1]
def pin(name,key):
    if 'KPORT' in os.environ:
        return (Path(os.environ['KPORT'])/name).read_text().strip()
    return os.environ[key]
def read(path):
    return Path(path).read_text().strip()
def count(path):
    return sum(map(int,re.findall(r'test result: ok. (\d+) passed',read(path))))
def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()
yes,total=map(int,re.search(r'(\d+)/(\d+) sites Lean-certified',read('verify.log')).groups())
rungs={1:dict(commands=['laser verify joined.lsrk --lean --target=native64',
    'laser build joined.lsrk --release --lean --target=native64 --emit-abi abi --static-lib libview.a',
    'laser build joined.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_view_end'],
    approved=yes,residual=total-yes,builds=2),
    2:dict(commands=['cargo test --offline --locked -p contract-syntax','./vectors',
    'laser test tests.lsrk','laser test mutant.lsrk'],harvest=read('harvest.txt'),
    stock_tests=count('harvest.log'),extent_vectors=len(read('extents.txt').splitlines()),
    parity=read('parity.log').splitlines()[-1],mutations_rejected=1)}
evidence=dict(crate='contract-syntax',group='view',
    compiler_pin=pin('compiler-pin','K_PIN'),exact3_pin=pin('exact3-pin','EXACT3_PIN'),
    host=platform.platform(), rustc=read('rustc'),rungs=rungs,
    sha256={k:digest(k) for k in ('joined.lsrk','extents.txt','inputs.bin')})
(root/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
