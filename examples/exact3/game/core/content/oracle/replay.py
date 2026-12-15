import json, os, platform, re, subprocess
from pathlib import Path
group = Path(os.environ["GROUP"])
src = Path("content.lsrk").read_text()
vectors = Path("vectors").read_text()
tests = []
def literal(h):
    return 'b"' + ''.join('\\x%02x'%b for b in bytes.fromhex(h)) + '"'
for i, line in enumerate(vectors.splitlines()):
    op, expected, raw = line.split(' ')
    assert op == 'hash'
    tests.append(f'pub fn test_gc_content_hash_{i}() -> bool:\n\treturn gc_content_hash({literal(raw)})=={expected}\n')
code = src + ''.join(tests)
def run(name, code):
    Path(name+'.lsrk').write_text(code)
    p = subprocess.run([os.environ['LASER'],'test',name+'.lsrk'],capture_output=True,text=True)
    log = p.stdout+p.stderr
    Path(name+'.log').write_text(log)
    print(log[-800:])
    return p.returncode, log
rc,log = run('cases',code)
assert not rc and f'{len(tests)}/{len(tests)} passed' in log
rc,log = run('mutant',code.replace('h=gd_hash_bytes(v: gd_hasher(), data: bytes','h=gd_hash_raw(v: gd_hasher(), data: bytes'))
assert rc and 'test_gc_content_hash_' in log
def lean(target):
    x=json.loads(Path(target+'.json').read_text())
    assert x['ok'] and x['lean_certify_ok'] and x['verification_mode']=='lean4'
    n=x['lean_approved_sites']
    return dict(approved=n,residual=x['lean_total_sites']-n)
receipt=dict(host=platform.platform(),exact3='fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f',
    compiler=Path(os.environ['KPORT'],'compiler-pin').read_text().strip() if 'KPORT' in os.environ else os.environ['COMPILER_PIN'],
    rung1=dict(command='laser verify --lean and laser build --lean --release',native64=lean('native64'),wasm32=lean('wasm32')),
    rung2=dict(command='cargo build --offline --locked -p exact-game-core, rustc oracle/reference.rs, laser test cases.lsrk and mutant.lsrk',passed=len(tests),mutations=1))
(group/'evidence.json').write_text(json.dumps(receipt,indent=2)+'\n')
