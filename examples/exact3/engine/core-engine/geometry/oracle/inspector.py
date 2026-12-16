"""Reproduce the two route tests and preserve each edited encoded plan."""
import hashlib
import json
import os
from pathlib import Path
import subprocess

CASES = ['keyed_modal_without_an_inspector_is_an_ordinary_sheet',
         'keyed_info_requires_a_keyed_sheet_and_unique_valid_routes']


def capture(tree, out, env):
    tests = tree / 'engine/core-engine/tests'
    body = (tests / 'layout_env_1245/inspector.rs').read_text()
    observer = Path('oracle/inspector.rs').read_text()
    observer += body[body.index('const SOURCE:'):body.index('#[test]')]
    for name in CASES:
        start = body.index('#[test]\nfn ' + name + '(')
        test = body[start:body.index('\n}', start) + 2]
        observer += '\n' + test.replace('contract::compile(', 'observe(').replace('Plan::decode(', 'decode(')
    entry = tests / 'ce_inspector.rs'
    entry.write_text(observer)
    out.unlink(missing_ok=True)
    command = ['cargo', 'test', '--offline', '--locked', '-p', 'exact-core-engine',
               '--features', 'development', '--test', 'ce_inspector', '--', '--test-threads=1']
    log = out.with_suffix('.log')
    try:
        with log.open('w') as stream:
            subprocess.run(command, cwd=tree, env=dict(env, CE_INSPECTOR=str(out)), stdout=stream,
                           stderr=subprocess.STDOUT, check=True)
    finally:
        entry.unlink()
    assert all(f'test {case} ... ok' in log.read_text() for case in CASES)
    rows = [json.loads(line) for line in out.read_text().splitlines()]
    assert len(rows) == 20 and sum(r[0] == 'plan' for r in rows) == 10
    return dict(command=' '.join(command), cases=['inspector::' + name for name in CASES],
                rows=len(rows), sha256=hashlib.sha256(out.read_bytes()).hexdigest())


def kernel():
    import clearance
    return (clearance.kernel(('cl_routes_settings',)) +
            Path('inspector.lsrk').read_text().expandtabs(2))


def generate(trace):
    import re
    code = Path('oracle/inspector.lsrk').read_text()
    n = 0
    for line in trace.read_text().splitlines():
        case, *row = json.loads(line)
        if case != 'source':
            continue
        src, modes, requests, error = row
        # Borrow the spellings, including backticks, without deciding
        # whether a key matches or which presentation takes precedence.
        entry = re.search(r'for (\w+) in stack\(nav\)', src)[1]
        local = re.search(r'for (\w+) in \["one"\] key=(\w+):', src)
        declared = re.search(r'info "/info"(?: (\w+))?\n', src)[1] or ''
        pane = next(line for line in src.splitlines() if 'testId="info"' in line)
        attrs = dict(re.findall(r'(\w+)=(\S+)', pane))
        fields = [entry, local[1] if local else '', local[2] if local else '',
                  attrs['navigationKey'], declared, attrs.get('navigationPresentation', '').strip('"'),
                  attrs.get('navigationInspector', ''), error]
        args = [key+':b' + json.dumps(value) for key, value in zip(
            ('entry','local','loop_key','key','declared','presentation','inspector','error'), fields)]
        if modes:
            assert modes[1] == 0 and requests in ([], [2]) and not error
        else:
            assert error
        args += ['mode:' + str(modes[2] if modes else 0), 'requested:' + str(len(requests))]
        code += f'\n@export_abi\nfn test_ce_inspector_route_{n}() -> bool:\n'
        code += '  return ce_geometry_inspect(' + ','.join(args) + ')\n'
        n += 1
    assert n == 10
    return code, code.count("fn test_ce_")


def run(work, trace):
    from replay import verify
    code, count = generate(trace)
    source = kernel()
    check = 'if inspector.len==0 and declared.len==0: return 1'
    assert source.count(check) == 1
    return verify(work, 'inspector_routes', source, code, count,
                  source.replace(check, check[:-1] + '0'), 'keep an ordinary keyed sheet as a push')
