import os, json, platform, subprocess, hashlib
from pathlib import Path
root=Path(os.environ['VIEWS'])
def verified(t):
    x=json.loads(Path(t+'.json').read_text())
    assert x['ok'] and x['lean_certify_ok'] and x['verification_mode']=='lean4'
    n=x['lean_approved_sites']
    return dict(approved=n,residual=x['lean_total_sites']-n)
def pin(name):
    p=Path(os.environ.get('KPORT','.'))/(name+'-pin')
    if p.exists(): return p.read_text().strip()
    return os.environ[name.upper()+'_PIN']
data=dict(compiler=pin('compiler'),rust=pin('exact3'),host=platform.platform(),
    rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),
    binary_sha256=hashlib.sha256(Path(os.environ['LASER']).read_bytes()).hexdigest(),
    rung1=dict(command='laser verify views.lsrk --lean --target=TARGET --json + laser build --lean --release',
        native64=verified('native64'),wasm32=verified('wasm32')),
    rung2=dict(command='cargo build --offline --locked --release -p exact-game-core, record, cmp, laser test tests.lsrk',
        vectors=len(Path('vectors').read_text().splitlines()),tests=Path('tests.lsrk').read_text().count('pub fn test_gc_')))
(root/'evidence.json').write_text(json.dumps(data,indent=2)+'\n')
