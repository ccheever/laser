"""Rebuild the web lead's own K, replay Rust bytes and account for each gate."""
import csv
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shlex
import shutil
import subprocess
import sys

env = os.environ
work = Path(env['TMPDIR'])
laser = env['LASER']
mode = sys.argv[1:] or ['check']
evidence = dict(compiler_pin=env['K_PIN'] if 'K_PIN' in env else env['LASER_PIN'],
                host=platform.platform(), failures=[])
stage = evidence['rung1'] = {'commands': []}


def clean(text):
    text = text.replace(str(Path.cwd()), '$WEB')
    for key in ('LASER', 'RUST_TREE', 'TMPDIR', 'CARGO_TARGET_DIR', 'LASER_CACHE_DIR', 'HOME'):
        if env.get(key):
            text = text.replace(env[key], '$'+key)
            text = text.replace(str(Path(env[key]).resolve()), '$'+key)
    return text


def run(*cmd, reject=False, **kwargs):
    label = clean(shlex.join(list(map(str, cmd))))
    stage['commands'].append(label)
    print(label[:132], flush=True)
    p = subprocess.run(cmd, text=True, capture_output=True, **kwargs)
    if bool(p.returncode) != reject:
        raise RuntimeError(label+'\n'+p.stdout[-4000:]+p.stderr[-4000:])
    return p.stdout


def stage_k():
    snapshot = Path('../base/snapshot')
    version = sorted(d.name for d in snapshot.iterdir() if d.is_dir() and d.name.isdigit())[-1]
    copies = {}
    for src in sorted(Path('vendor/base').glob('*/*.lsrk')):
        data = src.read_bytes()
        if data != (snapshot/version/src.name).read_bytes():
            raise ValueError(f'Stale shared code {src}, expected {version}')
        print(src.name, 'matches base', version)
        copies[src.name] = version
        shutil.copyfile(src, work/src.name)
    stage['base'] = copies
    shutil.copyfile('types.lsrk', work/'types.lsrk')
    src = work/'webembed.lsrk'
    src.write_text('\n'.join(Path('embed', f).read_text() for f in ['route_embed.lsrk', 'windows.lsrk']))
    stage['sha256'] = hashlib.sha256(src.read_bytes()).hexdigest()
    return src


def inventory():
    root = Path(env['RUST_TREE'])
    package = root/'web'
    files = {str(p.relative_to(root)): p.read_bytes().count(b'\n')
             for p in package.rglob('*.rs')
             if not any((d/'Cargo.toml').exists() for d in p.parents if package in d.parents)}
    groups = {}
    assigned, lead = set(), set()
    with Path('GROUPS.tsv').open() as stream:
        for row in csv.DictReader(stream, delimiter='\t'):
            name = row['group']
            assert re.fullmatch(r'[a-z0-9_]+', name) and name not in groups
            assert row['ready'] in ('yes', 'no') and row['state'] in ('open', 'lead', 'done')
            assert row['needs'] == '-' or set(row['needs'].split(',')) <= groups.keys()
            paths = row['paths'].split(',')
            assert len(paths) == len(set(paths)) and assigned.isdisjoint(paths)
            groups[name] = sum(files[path] for path in paths)
            assigned.update(paths)
            if name == 'embed':
                lead.update(paths)
    assert assigned == files.keys() and len(files) == 342 and sum(files.values()) == 151241
    with Path('coverage.csv').open() as stream:
        for row in csv.DictReader(stream):
            path = row['rust_path']
            lead.remove(path)
            assert int(row['rust_lines']) == files[path]
            assert all(Path(p).is_file() for p in row['k_paths'].split())
    assert not lead
    evidence['inventory'] = dict(files=len(files), lines=sum(files.values()), groups=len(groups),
                                 smallest=min(groups.values()), largest=max(groups.values()))


def rust_libs():
    rust = Path(env['RUST_TREE'])
    version = run('rustc', '--version').strip()
    channel = re.search(r'channel = "(.*?)"', (rust/'rust-toolchain.toml').read_text())[1]
    assert version.split()[1] == channel
    evidence.update(rustc=version, rust_pin=env['EXACT3_PIN'])
    log = run('cargo', 'build', '--offline', '--locked', '--release', '--manifest-path',
              rust/'Cargo.toml', '-p', 'exact-static-web', '--message-format=json')
    dirs, libs = set(), []
    for line in log.splitlines():
        row = json.loads(line)
        for f in row.get('filenames', []):
            if f.endswith(('.rlib', '.so', '.dylib')):
                dirs.add(str(Path(f).parent))
                if row['target']['name'] == 'exact_static_web':
                    libs.extend(['--extern', 'exact_static_web='+f])
    assert libs
    args = [arg for d in sorted(dirs) for arg in ('-L', d)] + libs
    (work/'rustlibs').write_text('\n'.join(args)+'\n')
    return ['-Cpanic=abort', '--edition=2021', '-O', '@'+str(work/'rustlibs')]


def harvest(libs):
    binary = work/'harvest'
    run('rustc', 'oracle/harvest.rs', *libs, '-o', binary)
    vectors = run(binary)
    path = Path('oracle/vectors.tsv')
    if mode == ['harvest']:
        path.write_text(vectors)
    if vectors != path.read_text():
        raise ValueError('Rust oracle differs from the committed vectors')
    stage['vectors'] = len(vectors.splitlines())
    stage['sha256'] = hashlib.sha256(vectors.encode()).hexdigest()


def replay(src):
    from vectors import cases
    tests = [src.read_text(), cases()]
    path = work/'replay.lsrk'
    path.write_text('\n'.join(tests))
    result = json.loads(run(laser, 'test', path, '--json'))
    assert result['ok'] and result['passed'] == tests[1].count('pub fn test_')
    assert result['arms'] == ['native-o3', 'native-asan-ubsan', 'pilot']
    stage.update(passed=result['passed'], arms=result['arms'])
    print(result, flush=True)
    from mutate import closure
    faults = [
        ('shadow selector', 'b":host"', 'b":root"'),
        ('light selector', 'b":scope"', 'b":host"'),
        ('media order', 'suffix.len>=9', 'suffix.len>9'),
        ('embed default', 'history: 1', 'history: 2'),
        ('standalone default', 'tag: 0', 'tag: 1'),
        ('document emits bytes', 'mode==0: return 0', 'mode==0: return 1'),
        ('memory stamp', 'routeMemIdx=0', 'routeMemIdx=1'),
        ('hash teardown', 'delete globalThis', 'void globalThis'),
        ('URL quoting', 'base_quote(s: url,', 'base_quote(s: b"",'),
        ('invalid tag', 'mode>2:', 'mode>3:'),
        ('exact capacity', 'text.len>dst.len-pos', 'text.len>=dst.len-pos'),
        ('undersized reservation', 'need=52+', 'need=51+'),
        ('lookahead', 'end-25', 'end-24'),
        ('window overlap', 'if not first: skip=20', 'if not first: skip=19'),
        ('hash framing', 'trim=27', 'trim=26'),
        ('window offer', 'return 65536', 'return 65535'),
    ]
    stage['refused'] = []
    baseline = closure(tests[0], tests[1])
    path = work/'seeded.lsrk'
    path.write_text(baseline)
    control = json.loads(run(laser, 'test', path, '--json'))
    assert control['ok'] and control['passed'] == result['passed']
    for label, good, bad in faults:
        assert tests[0].count(good) == 1, good
        path.write_text(closure(tests[0].replace(good, bad), tests[1]))
        refused = json.loads(run(laser, 'test', path, '--json', reject=True))
        assert refused['failed'] > 0 and not refused['ok']
        stage['refused'].append(label)


def native(libs):
    binary = work/'compare'
    run('rustc', 'oracle/compare.rs', *libs, '-L', work, '-lstatic=webembed', '-o', binary,
        env=dict(env, BINDINGS=str(work/'webembed.rs')))
    return binary


def verify_vectors():
    from integration import bypass
    libs = rust_libs()
    harvest(libs)
    driver = native(libs)
    windows, good, invalid = map(int, run(driver, '1200000').split())
    assert windows and good >= 1000000 and invalid and good+invalid == 1200000
    stage['generated'] = dict(windowed=windows, valid_per_writer=good, invalid_per_writer=invalid, seed='121200234ac0')
    stage['skipped_adapter_refused'] = bypass(work, run)


def main():
    global stage
    if mode not in (['harvest'], ['check'], ['bench'], ['k'], ['vectors'], ['capture'], ['mutations']):
        raise SystemExit('usage: ./check.sh [bench|k|harvest|vectors|capture|mutations]')
    if mode == ['mutations']:
        from audit import audit
        audit(stage, work, clean)
        return
    if mode != ['k']:
        inventory()
    src = stage_k()
    if mode == ['harvest']:
        harvest(rust_libs())
        return
    for target in ['native64', 'wasm32']:
        result = json.loads(run(laser, 'verify', src, '--target='+target, '--lean', '--json'))
        assert result['ok'] and result['lean_certify_ok'] and result['verification_mode'] == 'lean4'
        approved = result['lean_approved_sites']
        stage[target] = dict(approved=approved, residual=result['lean_total_sites']-approved)
    native_log = run(laser, 'build', src, '--release', '--lean', '--emit-abi', work,
        '--static-lib', work/'libwebembed.a')
    wasm_log = run(laser, 'build', src, '--release', '--lean', '--target=wasm32', '-o', work/'webembed.wasm')
    for target, log in [('native64', native_log), ('wasm32', wasm_log)]:
        a, t = map(int, re.search(r'LEAN (\d+)/(\d+)', log).groups())
        stage[target]['full_graph'] = dict(approved=a, residual=t-a)
    stage = evidence['rung2'] = {'commands': []}
    if mode == ['capture']:
        from integration import integrate
        integrate(stage, work, Path(env['RUST_TREE']), clean, capture=True)
        return
    if mode == ['bench']:
        from bench import benchmark
        benchmark(native(rust_libs()), evidence)
        return
    if mode != ['k']:
        verify_vectors()
    replay(src)
    stage['wasm'] = json.loads(run('node', 'oracle/wasm.mjs', work/'webembed.wasm'))
    if mode == ['check']:
        from integration import integrate
        Path('evidence.json').write_text(json.dumps(evidence, indent=2)+'\n')
        from audit import audit
        from concurrent.futures import ThreadPoolExecutor
        mutations = stage['mutations'] = {'commands': []}
        stage = evidence['rung3'] = {'commands': []}
        with ThreadPoolExecutor(max_workers=1) as pool:
            sweep = pool.submit(audit, mutations, work, clean)
            try:
                integrate(stage, work, Path(env['RUST_TREE']), clean)
            finally:
                sweep.result()


try:
    main()
except Exception as error:
    evidence['failures'].append(clean(str(error) or repr(error)))
    raise
finally:
    if mode in (['check'], ['vectors']):
        Path('evidence.json').write_text(json.dumps(evidence, indent=2)+'\n')
