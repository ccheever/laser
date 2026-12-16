"""Compile each published module through its sibling test client on both targets."""
from pathlib import Path
import json
import os


def exercise_shared(work, run, verify, digest):
    laser = os.environ['LASER']
    checks = {}
    units = sorted(Path('shared').glob('*.lsrk'))
    units += sorted(p for p in Path('shared/groups').glob('*.lsrk') if p.name != 'fields.lsrk')
    for unit in units:
        if unit.name.endswith('_test.lsrk'):
            continue
        client = unit.with_name(unit.stem+'_test.lsrk')
        assert 'from "'+unit.name+'" import ' in client.read_text(), unit
        result = json.loads(run(laser, 'test', client, '--json'))
        assert result['ok'] and result['passed'] > 0 and not result['failed']
        module = work/(unit.stem+'-shared.wasm')
        run(laser, 'build', client, '--target=wasm32', '--release', '--lean', '-o', module)
        count = int(run('node', 'oracle/wasm.js', module))
        assert count == result['passed']
        checks[str(unit)] = dict(source_sha256=digest(unit.read_text()),
            client_sha256=digest(client.read_text()), tests=count, wasm_tests=count,
            arms=result['arms'], native64=verify(client, 'native64'), wasm32=verify(client, 'wasm32'))
    return checks


def check_place(work, run, digest):
    """Read the macro constants from stock Rust without changing its workspace."""
    game = Path(os.environ['LANE_ROOT'])/'rust/game'
    output = run('cargo', 'build', '--locked', '--offline', '-p', 'exact-game-render-core',
                 '--message-format=json', cwd=game)
    libraries = {}
    paths = set()
    for line in output.splitlines():
        if not line.startswith('{'):
            continue
        item = json.loads(line)
        if item['reason'] == 'compiler-artifact':
            paths.update(Path(p).parent for p in item['filenames'] if p.endswith(('.rlib', '.so', '.dylib', '.dll')))
            name = item['target']['name']
            if name in ('exact_game_core', 'exact_game_render_core'):
                libraries[name], = [Path(p) for p in item['filenames'] if p.endswith('.rlib')]
    source = Path('oracle/listed.rs')
    exe = work/'listed-place'
    deps = ['-Ldependency='+str(p) for p in sorted(paths)]
    run('rustc', '--edition=2021', source, *deps,
        '--extern', 'exact_game_core='+str(libraries['exact_game_core']),
        '--extern', 'exact_game_render_core='+str(libraries['exact_game_render_core']), '-o', exe)
    declaration = run(exe).strip()
    fixture = Path('shared/listed_test.lsrk').read_text()
    assert fixture.count('return GsListed(schema: 41, type_key: 71, '+declaration+')') == 1, declaration
    return dict(component='exact_game_render_core::Place', declaration=declaration,
                oracle_sha256=digest(source.read_text()))


def callback_inputs():
    from faults import fixtures, sha, pin
    paths = ('shared/groups/callbacks.lsrk', 'shared/groups/callbacks_test.lsrk',
             'shared/groups/fields.lsrk', 'oracle/callbacks.rs', 'oracle/callback_checks.py',
             'oracle/mutation.py', 'oracle/wasm.js', 'oracle/test_report.py')
    return dict(compiler_pin=pin(), inputs={p:sha(Path(p)) for p in paths}, vendors=fixtures())


def check_callbacks(run):
    from faults import sha
    audit = Path('shared/groups/callbacks-audit.json')
    record = json.loads(audit.read_text())
    assert record['environment'] == callback_inputs(), 'Changed callbacks audit inputs. Refresh this sweep.'
    rows = record['edits']
    assert len(rows) == 40 and all(r['result']=='refused' for r in rows)
    lines = Path('shared/groups/callbacks.lsrk').read_text().splitlines()
    for row in rows:
        assert row['source'] == lines[int(row['line'])-1].strip() and row['was'] in row['source']
    value = run('cargo','run','--quiet','--locked','--offline','--manifest-path',
                'oracle/Cargo.toml','--bin','store-callbacks').strip()
    assert value.isdecimal() and ('\treturn hash=='+value) in Path('shared/groups/callbacks_test.lsrk').read_text().splitlines()
    return dict(stock=value, verified_mutations=len(rows), audit_sha256=sha(audit))
