"""Reproduce the two root geometry tests without a CoreEngine."""
import hashlib
import json
import os
from pathlib import Path
import subprocess

CASES = ['keyboard_geometry_only_on_root_main', 'env_math_preserves_f64_cancellation_and_2_to_25_clamping']


def capture(tree, out, env):
    tests = tree / 'engine/core-engine/tests'
    body = (tests / 'layout_env_1245.rs').read_text()
    observer = Path('oracle/layout.rs').read_text()
    for name in CASES:
        start = body.index('#[test]\nfn ' + name + '(')
        test = body[start:body.index('\n}', start) + 2]
        observer += '\n' + test.replace('contract::compile(', 'keyboard(').replace('eval_ops(', 'observe_math(')
    entry = tests / 'ce_layout.rs'
    entry.write_text(observer)
    out.unlink(missing_ok=True)
    command = ['cargo', 'test', '--offline', '--locked', '-p', 'exact-core-engine',
               '--features', 'development', '--test', 'ce_layout', '--', '--test-threads=1']
    log = out.with_suffix('.log')
    try:
        with log.open('w') as stream:
            subprocess.run(command, cwd=tree, env=dict(env, CE_LAYOUT=str(out)), stdout=stream,
                           stderr=subprocess.STDOUT, check=True)
    finally:
        entry.unlink()
    assert all(f'test {case} ... ok' in log.read_text() for case in CASES)
    rows = [json.loads(line) for line in out.read_text().splitlines()]
    assert [r[0] for r in rows] == ['math']*12 + ['keyboard']*5 + ['math']*58
    return dict(command=' '.join(command), cases=CASES, rows=len(rows),
                sha256=hashlib.sha256(out.read_bytes()).hexdigest())


def kernel():
    return '\n'.join(Path(name).read_text() for name in ('env_ops.lsrk', 'root.lsrk'))


def generate(path):
    from replay import encode
    data = []
    calls = []
    for line in path.read_text().splitlines():
        case, *row = json.loads(line)
        if case == 'math':
            words, expected = row
            data.extend([len(words), *words, expected & 0xffffffff, expected >> 32])
            continue
        assert case == 'keyboard'
        src, diagnostic, msg = row
        lines = src.split('  view:\n')[1].splitlines()
        tag, handler = lines[-1].strip().split()
        event = handler.split('=')[0]
        if diagnostic == 'lower-press-not-control':
            assert event == 'press'
        elif diagnostic:
            assert diagnostic == 'lower-keyboardgeometrychange-root'
            assert msg == '`keyboardgeometrychange` belongs to the root `main`'
        first = str(len(lines) == 1).lower()
        accept = str(diagnostic != 'lower-keyboardgeometrychange-root').lower()
        calls.append(f'\tif ce_geometry_keyboard(tag:b"{tag}",event:b"{event}",first:{first})!={accept}: return false')
    driver = Path('oracle/layout.lsrk').read_text()
    driver += '\n@export_abi\nfn test_ce_geometry_values() -> bool:\n'
    driver += '\treturn ce_geometry_compare(' + encode(data) + ')\n'
    driver += '\n@export_abi\nfn test_ce_geometry_keys() -> bool:\n' + '\n'.join(calls) + '\n\treturn true\n'
    return driver, driver.count('fn test_ce_')


def run(work, trace):
    from replay import verify
    code, count = generate(trace)
    source = kernel()
    check = 'edge=x0+w'
    assert source.count(check) == 1
    return verify(work, 'layout', source, code, count, source.replace(check, 'edge=x0-w'),
                  'subtract the segment width from its origin')


def mutation():
    import sys
    import tempfile
    if sys.argv[1:] == ['inspector']:
        import inspector
        code, count = inspector.generate(Path('oracle/inspector.jsonl'))
        source = inspector.kernel()
    else:
        code, count = generate(Path('oracle/layout.jsonl'))
        source = kernel()
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as work:
        path = Path(work) / 'layout.lsrk'
        path.write_text(source + code)
        command = [os.environ['LASER'], 'test', path.name, '--json', '--native-timeout-ms', '3600000']
        result = subprocess.run(command, cwd=work, text=True, capture_output=True)
        if result.returncode:
            print(result.stdout, result.stderr, file=sys.stderr)
            return 1
        check = json.loads(result.stdout)
        assert check['ok'] and check['passed'] == count
        assert [(e['path'], e['status']) for e in check['entries']] == [(path.name, 'complete')]
    return 0


if __name__ == '__main__':
    raise SystemExit(mutation())
