"""Reharvest from the reference, then test only joined K and frozen data."""
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sys
import tempfile

here = Path(__file__).resolve().parent
group = here.parent
core = Path(os.environ.get('HISTORY_CORE', group.parent)).resolve()
target = Path(os.environ['CARGO_TARGET_DIR']).resolve()
work = Path(tempfile.mkdtemp(prefix='history', dir=target))
laser = os.environ['LASER']
mode = sys.argv[1] if len(sys.argv) > 1 else 'check'
print(work, flush=True)


def run(*cmd, cwd=work, **kwargs):
    p = subprocess.run(cmd, cwd=cwd, text=True, stdout=subprocess.PIPE,
                       stderr=subprocess.STDOUT, **kwargs)
    if p.returncode:
        print(p.stdout[:1200], p.stdout[-500:])
        raise RuntimeError(cmd)
    return p.stdout


def parts(root, manifest):
    return [root / n for n in manifest.read_text().splitlines() if n and not n.startswith('#')]


def production():
    sources = parts(core, core / 'base/join') + [core / 'queue/input_recording.lsrk'] + parts(group, group / 'join')
    return ''.join(f.read_text().rstrip() + '\n' for f in sources)


def record():
    game = Path(os.environ['RUST_TREE']).resolve() / 'game'
    report = run('cargo', 'build', '--offline', '--locked', '--release', '-p',
                 'exact-game-core', '--message-format=json', cwd=game)
    artifacts = [json.loads(row) for row in report.splitlines() if row.startswith('{')]
    deps = sorted({str(Path(f).parent) for a in artifacts for f in a.get('filenames', [])})
    shutil.copy(game / 'core/examples/physics_baseline.rs', work)
    shutil.copy(here / 'record.rs', work)
    flags = ['--edition=2021', '-O', '-C', 'overflow-checks=yes', '--extern',
             f'exact_game_core={target}/release/libexact_game_core.rlib',
             *['-Ldependency=' + d for d in deps]]
    if mode == 'bench':
        shutil.copy(here / 'bench.rs', work)
        run('rustc', *flags, '-Lnative=.', '-lstatic=history', 'bench.rs')
        print(run('./bench'), end='')
        sys.exit()
    run('rustc', *flags, 'record.rs', '-o', 'record')
    return run('./record')


from replay import replay

def parity(src):
    (work / 'tests.lsrk').write_text(src)
    log = run(laser, 'test', 'tests.lsrk', '--target=native64')
    print(log[-300:])
    a, b = re.search(r'3-arm parity test [^:]+: (\d+)/(\d+) passed', log).groups()
    assert a == b and int(a) > 0
    return int(a)


def pin(name):
    if name == 'compiler' and 'K_PIN' in os.environ:
        return os.environ['K_PIN']
    if 'KPORT' in os.environ:
        f = Path(os.environ['KPORT']) / (name + '-pin')
        if f.exists():
            return f.read_text().strip()
    return os.environ[name.upper() + '_PIN']


src = production()
(work / 'history.lsrk').write_text(src)
frozen = here / 'vectors.txt'
if mode == 'replay':
    parity(src + replay(frozen.read_text()))
    sys.exit()
if mode == 'record':
    frozen.write_text(record())
    sys.exit()
assert mode in ('check', 'build', 'bench', 'differential')
lean = {}
for arch in ('native64', 'wasm32'):
    args = ['history.lsrk', '--lean', '--target=' + arch]
    data = json.loads(run(laser, 'verify', *args, '--json'))
    assert data['ok'] and data['verification_mode'] == 'lean4' and data['lean_certify_ok']
    approved = data['lean_approved_sites']
    lean[arch] = dict(approved=approved, residual=data['lean_total_sites'] - approved)
    output = ['--emit-abi', 'abi', '--static-lib', 'libhistory.a'] if arch == 'native64' else ['-o', 'history.wasm']
    run(laser, 'build', *args, '--release', *output)
print(lean)
if mode == 'build':
    sys.exit()
vectors = record()
assert vectors == frozen.read_text()
(work / 'vectors.txt').write_text(vectors)
wasm = int(run('node', here / 'wasm.mjs'))
tests = replay(vectors)
count = parity(src + tests)
mutations = [('word: 60,', 'word: 59,'), ('as_u64(ticks)', 'as_u64(ticks)+%1'),
             ('through>=now', 'through>now'), ('tick<confirmed', 'tick<=confirmed'),
             ('cost>GC_HISTORY_NONE-bytes', 'cost>=GC_HISTORY_NONE-bytes'),
             ('tag==7: return gd_copy', 'tag==12: return gd_copy'),
             ('saved==edits', 'saved!=edits'), ('left<=2', 'left<2'),
             ('if store: return 2', 'if store: return 1'),
             ('if staged or sealed', 'if staged and sealed')]
for old, new in mutations:
    assert old in src
    (work / 'mutant.lsrk').write_text(src.replace(old, new) + tests)
    p = subprocess.run([laser, 'test', 'mutant.lsrk'], cwd=work, text=True,
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    assert p.returncode and 'FAIL test_gc_' in p.stdout, p.stdout[-500:]
evidence = dict(exact3=pin('exact3'), compiler=pin('compiler'), rustc=run('rustc', '--version').strip(),
                host=platform.platform(), source=hashlib.sha256(src.encode()).hexdigest(),
                rung1=dict(command='laser verify --lean and laser build --lean --release', targets=lean),
                rung2=dict(command='./check.sh (cargo build --offline --locked --release, rustc -O, laser test, node wasm.mjs)',
                           tests=count, vectors=len(vectors.splitlines()), wasm=wasm, mutants=len(mutations)))
if mode == 'check':
    print('Running unmodified core and Drift tests', flush=True)
    print(run('bash', here / 'adapter/test.sh', work))
    integration = {'command': 'cargo test --offline --locked -p <package> in adapter scratch copy'}
    for package in ('exact-game-core', 'exact-game-drift'):
        log = (work / (package + '.log')).read_text()
        totals = re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored;', log)
        assert totals
        integration[package] = dict(passed=sum(int(a) for a, _ in totals),
                                    ignored=sum(int(b) for _, b in totals))
    evidence['rung3'] = integration
(group / 'evidence.json').write_text(json.dumps(evidence, indent=2) + '\n')
