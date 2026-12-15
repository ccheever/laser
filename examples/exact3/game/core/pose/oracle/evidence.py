import json, platform, hashlib
from pathlib import Path
root = Path(__file__).resolve().parents[1]
def verified(target):
    v=json.loads(Path(target+'.json').read_text())
    assert v['ok'] and v['lean_certify_ok'] and v['verification_mode']=='lean4'
    n=v['lean_approved_sites']
    return dict(approved=n,residual=v['lean_total_sites']-n)
receipt=dict(host=platform.platform(),compiler=Path('compiler-pin').read_text().strip(),
    exact3='fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f',
    source=hashlib.sha256(Path('pose.lsrk').read_bytes()).hexdigest(),
    rung1=dict(commands=['laser verify pose.lsrk --lean --target={native64,wasm32} --json','laser build --release --lean on both targets'],
               native=verified('native64'),wasm=verified('wasm32')),
    rung2=dict(commands=['cargo build --offline --locked -p exact-game-core','rustc roots.rs + ./roots','laser test tests.lsrk --json'],roots=Path('roots.bin').stat().st_size//88,mutants=1))
(root/'evidence.json').write_text(json.dumps(receipt,indent=2)+'\n')
