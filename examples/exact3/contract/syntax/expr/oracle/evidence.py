from pathlib import Path
import hashlib, json, os, platform, re, subprocess
g=Path(__file__).resolve().parents[1]
def numbers(log,pattern):
    return list(map(int,re.search(pattern,Path(log+'.log').read_text()).groups()))
approved,sites,residual=numbers('native',r'(\d+)/(\d+) CheckIr sites approved by Lean, (\d+) residual')
assert 'LEAN CHECKED' in Path('verify.log').read_text() and sites==approved+residual
assert [approved,sites]==numbers('wasm',r'LEAN (\d+)/(\d+)')
passed,total=numbers('parity',r'(\d+)/(\d+) passed')
assert total==passed and total>0
count,=numbers('wasm',r'(\d+) wasm observations')
negative=Path('negative.log').read_text().splitlines()
assert negative and all('refused' in line for line in negative)
def pin(key,f):
    return os.environ.get(key) or (Path(os.environ['KPORT'])/f).read_text().strip()
data=dict(compiler_pin=pin('K_PIN','compiler-pin'),exact3_pin=pin('EXACT3_PIN','exact3-pin'),
    rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),host=platform.platform(),
    hashes={name:hashlib.sha256(Path(name).read_bytes()).hexdigest() for name in ['joined.lsrk','vectors.txt']},
    rungs={'1':dict(commands=['laser verify joined.lsrk --lean --target=native64',
        'laser build joined.lsrk --release --lean --target=native64 --emit-abi abi --static-lib libjoined.a',
        'laser build joined.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_ex_look'],
        approved=approved,sites=sites,residual=residual),
        '2':dict(commands=['cargo build --offline --locked --release -p contract-syntax',
        'python3 oracle/inputs.py | ./vectors','laser test tests.lsrk','node oracle/wasm.js','python3 oracle/mutate.py'],
        tests=passed,wasm_observations=count,mutations=negative,vectors=len(Path('vectors.txt').read_text().splitlines()))})
(g/'evidence.json').write_text(json.dumps(data,indent=2)+'\n')
