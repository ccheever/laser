import os, json, re, platform, subprocess, hashlib
from pathlib import Path
q=Path(os.environ['Q'])
def pin(name):
    p=Path(os.getenv('KPORT','.'))/(name+'-pin')
    return p.read_text().strip() if p.exists() else os.environ[name.upper()+'_PIN']
def lean(target):
    d=json.loads(Path(target+'.json').read_text())
    assert d['ok'] and d['lean_certify_ok'] and d['verification_mode']=='lean4'
    n=d['lean_approved_sites']
    return dict(approved=n,residual=d['lean_total_sites']-n)
tests=re.search(r'(\d+)/(\d+) passed',Path('tests.log').read_text())
assert tests and tests[1]==tests[2]
receipt=dict(compiler=pin('compiler'),exact3=pin('exact3'),host=platform.platform(),
             rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),
             laser_sha256=hashlib.sha256(Path(os.environ['LASER']).read_bytes()).hexdigest(),
             rung1=dict(command='laser verify queue.lsrk --lean --target=TARGET --json and laser build --lean --release',
                        native64=lean('native64'),wasm32=lean('wasm32')),
             replay=dict(command='cargo build --offline --locked -p exact-game-core; ./guards; laser test tests.lsrk',passed=int(tests[1])))
(q/'evidence.json').write_text(json.dumps(receipt,indent=2)+'\n')
