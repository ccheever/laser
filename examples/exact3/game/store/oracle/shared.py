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
    checks['shared/groups/operations.lsrk']['audit'] = check_operations()
    return checks


def operation_inputs():
    from faults import fixtures, sha, pin
    paths = ('shared/groups/operations.lsrk', 'shared/groups/operations_test.lsrk',
             'shared/groups/fields.lsrk', 'oracle/fast.py', 'oracle/mutation.py',
             'oracle/wasm.js', 'oracle/test_report.py', 'oracle/audit.py')
    return dict(compiler_pin=pin(), inputs={p:sha(Path(p)) for p in paths}, vendors=fixtures())


def check_operations():
    from audit import known
    from faults import sha
    audit = Path('shared/groups/operations-audit.json')
    record = json.loads(audit.read_text())
    assert record['environment'] == operation_inputs(), 'Refresh the operations sweep'
    rows = record['edits']
    assert len(rows) == 40 and record['jobs'] <= 2
    file = 'shared/groups/operations.lsrk'
    lines = Path(file).read_text().splitlines()
    allowed = known()
    for row in rows:
        assert row['source'] == lines[int(row['line'])-1].strip() and row['was'] in row['source']
        assert row['result'] == 'refused' or (row['result'] == 'SURVIVED' and
               (file, row['line'], row['was'], row['became']) in allowed)
    return dict(audit_sha256=sha(audit), seeded=len(rows),
                refused=sum(row['result']=='refused' for row in rows))


def stock_libraries(run):
    """Locate the pinned Rust crates for the native witness clients."""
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
            if name in ('exact_game_core', 'exact_game_render_core', 'exact_game_store'):
                libraries[name], = [Path(p) for p in item['filenames'] if p.endswith('.rlib')]
    return ['-Ldependency='+str(p) for p in sorted(paths)], libraries


def check_place(work, run, digest):
    """Read the macro constants from stock Rust without changing its workspace."""
    deps, libraries = stock_libraries(run)
    source = Path('oracle/listed.rs')
    exe = work/'listed-place'
    run('rustc', '--edition=2021', source, *deps,
        '--extern', 'exact_game_core='+str(libraries['exact_game_core']),
        '--extern', 'exact_game_render_core='+str(libraries['exact_game_render_core']), '-o', exe)
    declaration = run(exe).strip()
    fixture = Path('shared/listed_test.lsrk').read_text()
    assert fixture.count('return GsListed(schema: 41, type_key: 71, '+declaration+')') == 1, declaration
    return dict(component='exact_game_render_core::Place', declaration=declaration,
                oracle_sha256=digest(source.read_text()),
                witnesses=check_witnesses(work, run, digest, deps, libraries))


def check_witnesses(work, run, digest, deps, libraries):
    from records import joined_fragment, with_operations
    root = Path('oracle/identity')
    paths = with_operations([Path('types.lsrk'), root/'session.lsrk'])
    source = work/'witnesses.lsrk'
    source.write_text('\n'.join(map(joined_fragment, paths)))
    abi = work/'witness-abi'
    data = json.loads(run(os.environ['LASER'], 'build', source, '--owner', 'GsWitnesses',
                          '--release', '--lean', '--emit-abi', abi,
                          '--static-lib', work/'libwitnesses.a', '--json'))
    assert data['verification_mode'] == 'lean4'
    exe = work/'witness-client'
    run('env', 'STORE_OWNER='+str(abi/'witnesses.rs'), 'rustc', '--edition=2021',
        root/'client.rs', *deps, '-L', work, '-l', 'static=witnesses',
        '--extern', 'exact_game_store='+str(libraries['exact_game_store']),
        '--extern', 'exact_game_render_core='+str(libraries['exact_game_render_core']), '-o', exe)
    assert run(exe).strip() == 'two types and two locations'
    return dict(types=2, locations=2, native=data['lean_ir'],
                inputs={p.name:digest(p.read_text()) for p in
                        (source, root/'client.rs', root/'witness.rs')})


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


def check_columns(work, run):
    """Check the live native owner against the original Rust column table."""
    import runpy
    from faults import sha
    root = Path('oracle/identity')
    slots = Path('holds/oracle/slot_check.py')
    runpy.run_path(str(slots))['check'](work, run)
    deps, libraries = stock_libraries(run)
    args = [*deps, '--extern', 'exact_game_store='+str(libraries['exact_game_store'])]
    exe = work/'hold-client'
    run('env', 'STORE_OWNER='+str(work/'loans/holds.rs'), 'rustc', '--edition=2021',
        root/'hold_client.rs', *args, '-L', work, '-l', 'static=holds', '-o', exe)
    assert run(exe).strip() == 'column roots passed at 64 and 512'
    error = run('rustc', '--edition=2021', root/'escape.rs', *args, '--crate-type=lib',
                '--emit=metadata', '-o', work/'escape.rmeta', reject=True)
    assert 'E0515' in error and 'root' in error, error
    inputs = [slots, slots.parent/'adapter/slots.rs', root/'columns.rs',
              root/'hold_client.rs', root/'escape.rs']
    return dict(slot_projection='passed', page_rows=[64, 512], escape='E0515',
                inputs={str(p):sha(p) for p in inputs})
