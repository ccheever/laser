"""Emit a receipt only after check.sh has completed each gate."""
import hashlib
import json
import platform
import os
import shutil
import subprocess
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

from results import checked
paths = ['replay.lsrk'] + (['base_replay.lsrk'] if crate == 'typeset' else [])
tests, wasm = checked(paths)
log = Path("mutations.log").read_text()
planned = int(re.search(r"^planned (\d+)$", log, re.M)[1])
rejected = [int(n) for n in re.findall(r"^rejected (\d+)", log, re.M)]
assert planned > 0 and rejected == list(range(1, planned+1))
mutations = len(rejected)
integration = results('integration.log')
suites = Path('integration.log').read_text()
commands = re.findall(r'^RUN (cargo test .*)', suites, re.M)
skipped = re.findall(r'^NOT RUN (.*)', suites, re.M)
assert len(integration) == len(commands) and all(r['passed'] for r in integration)
assert len(commands) + len(skipped) == 3
assert not skipped or (crate == 'typeset' and len(skipped) == 2)

def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()

tree = Path(os.environ['RUST_TREE'])
pin = None
if (tree/'.git').exists():
    pin = subprocess.check_output(['git', '-C', str(tree), 'rev-parse', 'HEAD'], text=True).strip()
inputs = {str(p.relative_to(tree)): digest(p) for p in sorted((tree/'text'/crate).rglob('*.rs'))}
result = dict(
    rust=dict(revision=pin, declared=os.getenv('EXACT3_PIN'), sha256=inputs),
    laser=dict(declared=os.getenv('K_PIN') or os.getenv('LASER_PIN'), sha256=digest(shutil.which(os.environ['LASER'])),
               lean_sha256=digest(shutil.which(os.environ['LASER_LEAN_CHECK']))),
    rustc=Path('rustc.log').read_text().splitlines(),
    cargo=Path('cargo.log').read_text().strip(),
    host=platform.platform(),
    rungs={
        '1': dict(commands=[
            *[f'laser verify {crate}.lsrk --target={t} --lean' for t in proof],
            f'laser build {crate}.lsrk --target=native64 --release --lean --emit-abi "$K_ABI" --static-lib "$K_ABI/lib{crate}.a"'],
            production=proof),
        '2': dict(commands=[
            'bash oracle/workspace.sh '+crate,
            'cargo run --offline --locked --release --bin record',
            'laser test '+' '.join(paths)+' --target=native64 --json',
            *[cmd for path in paths for cmd in (
                f'laser build {path} --target=wasm32 --release --lean -o {Path(path).stem}.wasm',
                f'node oracle/wasm.cjs {Path(path).stem}.wasm')],
            re.search(r'^cargo rustc .*', (src/'check.sh').read_text(), re.M)[0],
            f'$CARGO_TARGET_DIR/release/{crate}-oracle',
            'python3 oracle/mutate.py', 'python3 oracle/reach.py '+crate],
            rust_tests=sum(r['passed'] for r in results('reference.log')),
            entries=tests['entries'], report_version=tests['test_report_version'],
            trace=Path('reach.log').read_text().splitlines(),
            tests=tests['passed'], arms=tests['arms'], wasm=wasm,
            vectors=Path('counts.txt').read_text().strip(),
            sha256=hashlib.sha256(Path('vectors.bin').read_bytes()).hexdigest(),
            mutations=mutations, differential=Path('diff.log').read_text().splitlines()),
        '3': dict(commands=commands, results=integration, not_run=skipped)
    })
if crate == 'typeset':
    result['base'] = dict(snapshot=(src/'vendor/base/SNAPSHOT').read_text().strip(),
                          sha256=digest(src/'vendor/base/text.lsrk'))
    result['unicode'] = Path('unicode.log').read_text().splitlines()
(src/'evidence.json').write_text(json.dumps(result, indent=2)+'\n')
