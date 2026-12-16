import hashlib
import json
import os
import platform
import re
import shutil
import subprocess
import sys
from pathlib import Path

root = Path.cwd()
work = Path(os.environ['TMPDIR']).resolve()
laser = os.environ['LASER']
rust = Path(os.environ.get('RUST_TREE', '.')).resolve()
mode = sys.argv[1] if len(sys.argv) > 1 else 'check'
commands = []
native = os.environ.copy()
if sys.platform == 'darwin':
    sdks = sorted(Path('/Library/Developer/CommandLineTools/SDKs').glob('MacOSX26*.sdk'))
    if sdks:
        native['SDKROOT'] = str(sdks[-1].resolve())


def run(args, cwd=work, env=None):
    print('Running', *args, flush=True)
    commands.append(' '.join(map(str, args)).replace(str(work), '$WORK').replace(laser, 'laser').replace(str(work.parent), '$CARGO_TARGET_DIR'))
    proc = subprocess.run(args, cwd=cwd, env=env, text=True, stdout=subprocess.PIPE,
                          stderr=subprocess.PIPE)
    if proc.returncode:
        print(proc.stdout[:1500],proc.stderr[-2500:])
        raise RuntimeError(f'{args[0]} exited {proc.returncode}')
    return proc.stdout if proc.stdout else proc.stderr


def join():
    snapshots = Path('../../../base/snapshot')
    for path in Path('vendor/base').glob('*/*.lsrk'):
        original = max(snapshots.iterdir()) / path.name
        if original.read_bytes() != path.read_bytes():
            raise RuntimeError(f'stale {path}, expected {original}')
        print('Matched', original)
    shutil.copy('../types.lsrk', work)
    shutil.copy('vendor/canvas/fields.lsrk', work)
    sources = [Path(p).read_text() for p in Path('order').read_text().splitlines()]
    lines = '\n'.join(sources).splitlines()
    lines.sort(key=lambda s: not s.startswith('from "'))
    source = '\n'.join(lines) + '\n'
    (work/'canvas.lsrk').write_text(source)
    return source


def literal(data):
    return 'b"' + ''.join(chr(x) if 32 <= x < 127 and x not in (34,92)
                          else f'\\x{x:02x}' for x in data) + '"'


def replay(vectors):
    tests = []
    for i, (name, raw, expected) in enumerate(vectors):
        call = f'at_canvas_{name}(edit dst: buf.as_mut_slice())'
        if name=='commands':
            call = f'at_recorded_canvas_commands(s: {literal(raw)}, edit dst: buf.as_mut_slice())'
        tests.append(f'''pub fn test_at_canvas_{i}() -> bool:
	var buf: FixedArray[u8, {len(expected)+1}]=fixed_new()
	let n={call}
	let data=buf.as_slice()
	return n=={len(expected)} and data.eq_at(0,{literal(expected)}) and data[{len(expected)}]==0
''')
    return '\n'.join(tests)


def verify(source):
    log = run([laser, 'build', 'canvas.lsrk', '--release', '--lean', '--static-lib',
               'libcanvas.a', '--emit-abi', 'abi'], env=native)
    print(log[-550:])
    a, n = map(int, re.search(r'(?:LEAN )?(\d+)/(\d+)(?: CheckIr sites approved by Lean|\))', log).groups())
    return dict(approved=a, residual=n-a, sha256=hashlib.sha256(source.encode()).hexdigest())


def test(source, vectors):
    (work/'tests.lsrk').write_text(source + replay(vectors))
    log = run([laser, 'test', 'tests.lsrk', '--json', '--pilot-fuel', '200000000'], env=native)
    report = json.loads(log)
    assert report['ok'] and report['passed'] >= len(vectors)
    assert [(e['path'],e['status']) for e in report['entries']] == [('tests.lsrk','complete')]
    return report['passed']


def main():
    source = join()
    lean = verify(source)
    if mode == 'build':
        return
    from harvest import harvest, reference
    if mode in ('bench','compare','check'):
        args = reference(rust, root, work, run)
        shutil.copy('oracle/adapter/commands.rs',work)
        shutil.copy('oracle/compare.rs',work)
        run(args+['compare.rs','-L.','-lstatic=canvas','-o','compare'])
        result = run(['./compare',mode])
        print(result)
        if mode != 'check':
            if mode == 'bench':
                Path('benchmark.csv').write_text(result)
            return
        comparisons = int(result)
        assert comparisons >= 1000000
    vectors = harvest(rust, root, work, run)
    rows = [[name, data.hex(), value.hex()] for name,data,value in vectors]
    fixture = Path('oracle/vectors.json')
    if mode == 'harvest':
        fixture.write_text(json.dumps(rows, indent=1)+'\n')
    assert rows == json.loads(fixture.read_text())
    results = dict(compiler_pin=os.environ['K_PIN'], rust_pin=os.environ['EXACT3_PIN'],
                   rustc=run(['rustc','--version']).strip(), host=platform.platform(),
                   lean=lean, generated=locals().get('comparisons',0), vectors=len(rows), native_tests=test(source,vectors),
                   commands=commands)
    Path('evidence.json').write_text(json.dumps(results,indent=2)+'\n')


if __name__ == '__main__':
    main()
