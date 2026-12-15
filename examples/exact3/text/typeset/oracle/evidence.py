"""Emit a receipt only after check.sh has completed each gate."""
import hashlib
import json
import platform
import re
import sys
from pathlib import Path

src = Path(sys.argv[1])
crate = src.name
def results(name):
    return [dict(passed=int(p), ignored=int(i)) for p, i in re.findall(
        r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored', Path(name).read_text())]

proof = {}
for target in ['native64', 'wasm32']:
    out = Path(target + '.verify').read_text()
    ok, total = map(int, re.search(r'LEAN CHECKED .*? (\d+)/(\d+) sites Lean-certified', out).groups())
    proof[target] = dict(approved=ok, residual=total-ok)

tests = json.loads(Path('replay.log').read_text())
wasm = int(Path('wasm.log').read_text().split()[0])
assert tests['ok'] and tests['passed'] == wasm and len(tests['arms']) == 3
mutations = Path('mutations.log').read_text().count('rejected ')
assert mutations == {'balance': 18, 'typeset': 46}[crate]
integration = results('integration.log')
commands = re.findall(r'^cargo test .*', (src/'oracle/integrate.sh').read_text(), re.M)
assert len(integration) == len(commands) >= 2 and all(r['passed'] for r in integration)
result = dict(
    rust='fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f',
    laser='af0e038d40604495d1dd9d5f1d0fccee0baa4487',
    host=platform.platform(),
    rungs={
        '1': dict(commands=[
            *[f'laser verify {crate}.lsrk --target={t} --lean' for t in proof],
            f'laser build {crate}.lsrk --target=native64 --release --lean --emit-abi "$K_ABI" --static-lib "$K_ABI/lib{crate}.a"'],
            production=proof),
        '2': dict(commands=[
            'bash oracle/workspace.sh '+crate,
            'cargo run --offline --locked --release --bin record',
            'laser test replay.lsrk --target=native64 --json',
            'laser build replay.lsrk --target=wasm32 --release --lean -o replay.wasm',
            'node oracle/wasm.cjs replay.wasm',
            re.search(r'^cargo rustc .*', (src/'check.sh').read_text(), re.M)[0],
            f'$CARGO_TARGET_DIR/release/{crate}-oracle',
            'python3 oracle/mutate.py'],
            rust_tests=sum(r['passed'] for r in results('reference.log')),
            tests=tests['passed'], arms=tests['arms'], wasm=wasm,
            vectors=Path('counts.txt').read_text().strip(),
            sha256=hashlib.sha256(Path('vectors.bin').read_bytes()).hexdigest(),
            mutations=mutations, differential=Path('diff.log').read_text().splitlines()),
        '3': dict(commands=commands, results=integration)
    })
(src/'evidence.json').write_text(json.dumps(result, indent=2)+'\n')
