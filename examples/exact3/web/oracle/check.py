"""Rebuild the web lead's own K, replay Rust bytes and account for each gate."""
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
    for key in ('LASER', 'RUST_TREE', 'TMPDIR', 'CARGO_TARGET_DIR', 'LASER_CACHE_DIR'):
        if env.get(key):
            text = text.replace(env[key], '$'+key)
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
    src.write_text(Path('embed/css.lsrk').read_text())
    stage['sha256'] = hashlib.sha256(src.read_bytes()).hexdigest()
    return src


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


def literal(data):
    return 'b"'+''.join('\\x%02x' % byte for byte in data)+'"'


def replay(src):
    tests = [src.read_text(), Path('oracle/replay.lsrk').read_text()]
    for idx, row in enumerate(Path('oracle/vectors.tsv').read_text().splitlines()):
        op, arg, raw, expected = row.split('\t')
        args = f'css: {literal(bytes.fromhex(raw))}, expected: {literal(bytes.fromhex(expected))}'
        tests.append(f'pub fn test_web_vector_{idx}() -> bool:\n\tfacets fuel\n\treturn web_test_{op}({args})\n')
    path = work/'replay.lsrk'
    path.write_text('\n'.join(tests))
    result = json.loads(run(laser, 'test', path, '--json'))
    assert result['ok'] and result['passed'] == len(tests)-1
    assert result['arms'] == ['native-o3', 'native-asan-ubsan', 'pilot']
    stage.update(passed=result['passed'], arms=result['arms'])
    print(result, flush=True)
    mutant = tests[0].replace('b":host"', 'b":root"')
    assert mutant != tests[0]
    path.write_text('\n'.join([mutant, *tests[1:]]))
    refused = json.loads(run(laser, 'test', path, '--json', reject=True))
    assert refused['failed'] > 0 and not refused['ok']
    stage['refused'] = ['wrong shadow selector']


def main():
    global stage
    src = stage_k()
    if mode == ['harvest']:
        harvest(rust_libs())
        return
    for target in ['native64', 'wasm32']:
        result = json.loads(run(laser, 'verify', src, '--target='+target, '--lean', '--json'))
        assert result['ok'] and result['lean_certify_ok'] and result['verification_mode'] == 'lean4'
        approved = result['lean_approved_sites']
        stage[target] = dict(approved=approved, residual=result['lean_total_sites']-approved)
    run(laser, 'build', src, '--release', '--lean', '--emit-abi', work,
        '--static-lib', work/'libwebembed.a')
    run(laser, 'build', src, '--release', '--lean', '--target=wasm32', '-o', work/'webembed.wasm')
    stage = evidence['rung2'] = {'commands': []}
    if mode != ['k']:
        harvest(rust_libs())
    replay(src)
    stage['wasm'] = json.loads(run('node', 'oracle/wasm.mjs', work/'webembed.wasm'))


try:
    main()
except Exception as error:
    evidence['failures'].append(clean(str(error)))
    raise
finally:
    if mode == ['check']:
        Path('evidence.json').write_text(json.dumps(evidence, indent=2)+'\n')
