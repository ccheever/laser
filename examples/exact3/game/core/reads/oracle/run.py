"""Rebuild in scratch. The checkout remains read-only."""
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
import os
from pathlib import Path
import platform
import subprocess
import sys

from vectors import assemble, source_files, sources
from receipt import integration, results, transcript
from mutate import edits
from parity import completed

home = Path(__file__).resolve().parents[1]
env = os.environ
laser = env['LASER']
mode = sys.argv[1]
commands = {}


def run(args, rung, cwd=None, log=None):
    display = list(map(str, args))
    if args[0]=='rustc':
        display = [x for x in display if not x.startswith('-Ldependency=')] + ['$cargo_dependency_paths']
    commands.setdefault(str(rung), []).append(' '.join(display)
        .replace(laser, 'laser').replace(str(home), '$reads')
        .replace(str(Path.cwd()), '$out').replace(env['CARGO_TARGET_DIR'], '$CARGO_TARGET_DIR'))
    p = subprocess.run(args, cwd=cwd, text=True, stdout=subprocess.PIPE)
    if log:
        Path(log).write_text(p.stdout)
    if p.returncode:
        print(p.stdout[-2000:])
        p.check_returncode()
    return p.stdout


def pin(name):
    keys = ('K_PIN', 'LASER_PIN', 'COMPILER_PIN') if name == 'compiler' else ('EXACT3_PIN',)
    values = {env[key] for key in keys if env.get(key)}
    if env.get('KPORT'):
        path = Path(env['KPORT']) / (name + '-pin')
        if path.is_file():
            values.add(path.read_text().strip())
    if len(values) != 1:
        raise RuntimeError(f'Missing or inconsistent {name} pins: {values}')
    return values.pop()


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def build():
    Path('reads.lsrk').write_text(sources(home.parent))
    lean = {}
    for arch in ['native64', 'wasm32']:
        target = '--target=' + arch
        result = json.loads(run([laser, 'verify', 'reads.lsrk', '--lean', target, '--json'], 1))
        assert result['ok'] and result['lean_certify_ok'] and result['verification_mode'] == 'lean4'
        approved, total = result['lean_approved_sites'], result['lean_total_sites']
        lean[arch] = dict(approved=approved, total=total, residual=total-approved)
        flags = ['--emit-abi', 'abi', '--static-lib', 'libreads.a'] if arch == 'native64' else ['-o', 'reads.wasm']
        run([laser, 'build', 'reads.lsrk', '--lean', '--release', target, *flags], 1, log=arch+'.log')
    print(lean, flush=True)
    return lean


def clock():
    game = Path(env['RUST_TREE']) / 'game'
    artifacts = run(['cargo', 'build', '--offline', '--locked', '--release', '-p', 'exact-game-core', '--message-format=json'], 2, game)
    libs = sorted({f'-Ldependency={Path(f).parent}' for row in artifacts.splitlines() for f in json.loads(row).get('filenames', [])})
    core, = [f for row in artifacts.splitlines() for f in json.loads(row).get('filenames', [])
             if Path(f).name.startswith('libexact_game_core') and f.endswith('.rlib')]
    Path('clock.rs').write_text((game / 'core/tests/before.rs').read_text() + '\n' +
                                (home / 'oracle/clock.rs').read_text())
    env['CARGO_PKG_NAME'] = 'exact-game-core'
    rustc = ['rustc', '--edition=2021', '-O', '-Coverflow-checks=yes', '-Ccodegen-units=1',
             '-Adead_code', '--extern', f'exact_game_core={core}',
             *libs, str(Path.cwd() / 'clock.rs')]
    run(rustc + ['-o', str(Path.cwd() / 'reference')], 2, game)
    vectors = run(['./reference'], 2, log='clock.txt')
    env['READ_ABI'] = str(Path.cwd() / 'abi/reads.rs')
    run(rustc + ['--cfg', 'with_k', f'-Lnative={Path.cwd()}', '-lstatic=reads',
                 '-o', str(Path.cwd() / 'paired')], 2, game)
    assert vectors == run(['./paired'], 2)
    del env['CARGO_PKG_NAME']
    if mode == 'bench':
        print('before,420000 calls per arm\nround,rust_ns,k_ns,count', flush=True)
        with subprocess.Popen(['./paired', 'bench'], stdout=subprocess.DEVNULL) as child:
            _, status, usage = os.wait4(child.pid, 0)
            child.returncode = os.waitstatus_to_exitcode(status)
            if child.returncode:
                raise SystemExit(child.returncode)
        rss = usage.ru_maxrss
        print('peak_rss_kib=' + str(rss // 1024 if sys.platform == 'darwin' else rss))
        sys.exit()
    assert vectors == (home / 'oracle/clock.txt').read_text()
    return vectors.splitlines()


def replay(rows):
    program = assemble(sources(home.parent), rows)
    result = run([laser, 'test', 'tests.lsrk', '--target=native64', '--json'], 2, log='tests.log')
    count, failed = completed('tests.lsrk', program, result)
    assert not failed, failed
    print(f'{count} three-arm tests passed', flush=True)
    run([laser, 'build', 'driver.lsrk', '--target=wasm32', '--release', '--lean',
         '-o', 'driver.wasm'], 2, log='driver.log')
    print(run(['node', home/'oracle/wasm.mjs'], 2), flush=True)
    run(['python3', '-B', home/'oracle/mutate.py'], 2, log='mutations.log')
    rejected = [line.split()[1] for line in Path('mutations.log').read_text().splitlines()
                if line.startswith('rejected ')]
    assert rejected == list(edits)
    print(f'{len(rejected)} mutations rejected', flush=True)
    return dict(clock_vectors=len(rows), clock_sha256=digest('clock.txt'), tests=int(count),
                snapshots=len(Path('trace.txt').read_text().splitlines()), batches=len(list(Path('.').glob('batch*.bin'))),
                boundary_sha256=digest('boundary.txt'), boundary_cases=len(Path('boundary.txt').read_text().splitlines()),
                stock_release_wasm_check=True, dt_comparisons=int(Path('dt-count').read_text()),
                identity_comparisons=int(Path('identity-count').read_text()),
                snapshots_sha256=digest('trace.txt'), cases_sha256=digest('stock.txt'),
                arms=['native-O3', 'ASan/UBSan forced checks', 'Pilot', 'wasm32 replay'],
                mutations_rejected=len(rejected), refused=rejected)


def harvest():
    print('Recording reference tests and private snapshots', flush=True)
    run(['python3', '-B', home/'oracle/harvest.py'], 2)
    commands['2'].extend([
        'cargo check --offline --locked --release --target wasm32-unknown-unknown -p exact-game-core',
        'cargo test --offline --locked -p exact-game-core --lib -- --nocapture --test-threads=1 read::',
        'cargo test --offline --locked -p exact-game-core --test suite -- --nocapture --test-threads=1 before:: marks:: present_reads::',
    ])
    assert results('stock-lib')['passed'] and results('stock-suite')['passed']
    assert Path('boundary.txt').read_bytes() == (home/'oracle/boundary.txt').read_bytes()
    assert Path('trace.txt').read_bytes() == (home/'oracle/trace.txt').read_bytes()
    text = transcript('stock-lib.log', 'stock-suite.log')
    Path('stock.txt').write_text(text)
    assert text == (home/'oracle/cases.txt').read_text()


def source_hashes():
    core = home.parent
    return {str(path.relative_to(core)): digest(path) for path in source_files(core)}


inputs = source_hashes()
compiler = pin('compiler')
binary = digest(laser)
checker = digest(env['LASER_LEAN_CHECK'])
lean = build()
if mode == 'build':
    sys.exit()
clock_rows = clock()
# Each Cargo workspace has its own output tree. The adapter only uses the
# verified library and bindings. Both transcripts must pass before publication.
with ThreadPoolExecutor(max_workers=1) as pool:
    print('Running unmodified core and Drift tests with the K adapter', flush=True)
    adapter = pool.submit(subprocess.run, ['bash', home/'oracle/adapter/check.sh'], check=True)
    harvest()
    data = replay(clock_rows)
    adapter.result()
integrated = integration()
assert compiler == pin('compiler') and binary == digest(laser) and checker == digest(env['LASER_LEAN_CHECK'])
assert inputs == source_hashes() and Path('reads.lsrk').read_text() == sources(home.parent)
evidence = dict(group='reads', compiler_pin=compiler,
                exact3_pin=pin('exact3'), compiler_sha256=binary, lean_checker_sha256=checker,
                host=[platform.system(), platform.release(), platform.machine(), subprocess.check_output(
                    ['rustc', '--version'], cwd=Path(env['RUST_TREE']) / 'game', text=True).strip()],
                library_sha256=digest('reads.lsrk'), sources_sha256=inputs,
                rungs={'1': dict(**lean, commands=commands['1']), '2': dict(**data, commands=commands['2']),
                       '3': integrated})
Path('evidence.json').write_text(json.dumps(evidence, indent=2) + '\n')
print(integrated)
print('Evidence in', Path.cwd()/'evidence.json')
