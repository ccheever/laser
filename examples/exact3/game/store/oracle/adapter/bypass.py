"""Check real Rust tests with one K binding skipped at a time in scratch."""
import os
from pathlib import Path
import re

# No allocation on an ordinary call. The first debug invocation reads the
# opt-in selector. Trace and bypass modes are used only in dedicated reruns.
HOOK = '''
#[cfg(debug_assertions)]
fn store_probe() -> &'static str {
    static MODE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    MODE.get_or_init(|| std::env::var("STORE_TEST_PROBE").unwrap_or_default())
}
'''


def instrument(work, game):
    os.environ.pop('STORE_TEST_PROBE', None)
    folder = work/'probes'
    folder.mkdir(exist_ok=True)
    src = game/'store/src'
    lib = src/'lib.rs'
    lib.write_text(lib.read_text()+HOOK)
    entries = set()
    os.environ['SCHEMA_BINDINGS'] = str(work/'schema/abi/schema_owner.rs')
    os.environ['HISTORY_BINDINGS'] = str(work/'history/abi/history.rs')
    for key in ('SCHEMA_BINDINGS','HISTORY_BINDINGS','STORE_BINDINGS','SLAB_BINDINGS','SLOT_BINDINGS','HOLD_BINDINGS','TIE_BINDINGS'):
        source = Path(os.environ[key])
        target = folder/source.name
        domain = 'schema' if key == 'SCHEMA_BINDINGS' else source.stem
        text = source.read_text()
        # Keep release compilation identical. In a debug replay, the skip
        # exits before calling K. Mark the control only after the FFI call.
        def wrap(m):
            tag = domain+'.'+m['name']
            assert tag not in entries
            entries.add(tag)
            error = 'LaserError::Fail(9001)' if domain == 'store' else 'Error::Refused'
            # A valid but wrong answer checks that the consumer observes
            # the result even when the foreign call itself succeeded.
            answers = {'store.gs_index_edits': 'GsProjection::default()',
                       'store.gs_paged_schema': '0xffffffff00000000_u64',
                       'store.gs_prepared_contract': 'GsProjection::default()',
                       'ties.gs_load_charges': 'false', 'ties.gs_save_charges': 'u32::MAX',
                       'store.gs_clone_step': 'GsRowStep { state: 2, ..Default::default() }',
                       'store.gs_destroy_step': 'GsRowStep::default()', 'store.gs_listed_slot': '4294967296', 'store.gs_register': 'GsRegistration::default()', 'store.gs_transfer': '0',
                       'store.gs_page_address': 'u64::MAX', 'store.gs_paged_contains': 'false', 'store.gs_paged_loan': 'GsRowLoan::default()',
                       'store.gs_paged_write': '0', 'store.gs_paged_publish': 'false'}
            wrong = ''
            if tag in answers:
                wrong = f'''
        #[cfg(debug_assertions)]
        if crate::store_probe() == "answer:{tag}" {{
            eprintln!("K_REPLACED {tag}");
            return Ok({answers[tag]});
        }}
'''
            return m['header']+f'''
        #[cfg(debug_assertions)]
        if crate::store_probe() == "{tag}" && !std::thread::panicking() {{
            static SKIPPED: std::sync::Once = std::sync::Once::new();
            if !SKIPPED.is_completed() {{
                SKIPPED.call_once(|| eprintln!("K_SKIPPED {tag}"));
                return Err({error});
            }}
        }}
'''+m['body']+wrong+f'''
        #[cfg(debug_assertions)]
        if crate::store_probe() == "trace" {{
            static HIT: std::sync::Once = std::sync::Once::new();
            HIT.call_once(|| eprintln!("K_REACHED {tag} {{}}", std::thread::current().name().unwrap_or("")));
        }}
'''
        code = re.sub(r'(?P<header>^ *(?:pub fn )(?:r#)?(?P<name>gs_\w+)\([^\n]*\) -> Result<[^\n]*\{)'
                      r'(?P<body>.*?^ *(?:let (?:pair|st) = |status\()unsafe \{ [^\n]+;)', wrap, text, flags=re.S|re.M)
        declarations = re.findall(r'^ *pub fn (?:r#)?(gs_\w+)\(', text, re.M)
        assert all(domain+'.'+f in entries for f in declarations), (domain, declarations)
        # Both owner adapters include the scratch bindings by fixed file name.
        if key in ('SCHEMA_BINDINGS', 'HISTORY_BINDINGS'):
            target = source
        target.write_text(code)
        os.environ[key] = str(target)
    return sorted(entries)


def setup(lane, work, game, run):
    assert Path(os.environ['STORE_TOOLS']).is_file()
    example = game/'store/examples/store_boundaries.rs'
    example.write_bytes(Path('oracle/boundaries.rs').read_bytes())
    target = lane/'scratch/target'
    run('cargo', 'build', '--locked', '--offline', '--manifest-path', 'oracle/Cargo.toml',
        '--target-dir', target, '--bin', 'store-boundaries')
    return run(target/'debug/store-boundaries')


def check(work, game, entries, output, expected, run):
    import csv
    from collections import defaultdict
    scope = set()
    for src in (game/'store/src').rglob('*.rs'):
        scope.update(re.findall(r'\b(gs_\w+)\s*\(', src.read_text()))
    linked = {key for key in entries if key.split('.')[1] in scope}
    cases = defaultdict(list)
    for path in [Path('oracle/adapter/probes.tsv'), *sorted(Path('.').glob('*/oracle/probes.tsv'))]:
        with path.open() as tsv:
            for row in csv.DictReader(tsv, delimiter='\t'):
                cases[row['binary'], row['case']].append(row['entry'])
    planned = [key for keys in cases.values() for key in keys]
    assert len(planned) == len(set(planned)) and set(planned) == linked, (set(planned)^linked)
    # Take paths from this Cargo invocation. There may be stale executables
    # or same-named tests in core on a warm target.
    paths = {}
    for line in output.splitlines():
        lib = re.search(r'Running unittests src/lib\.rs \((.*)\)$', line)
        if lib and 'exact-game-core' not in lib[1]:
            paths['lib'] = Path(lib[1])
        m = re.search(r'(?:Running|Executable) tests/(\w+)\.rs \((.*)\)$', line)
        if m and 'exact-game-core' not in m[2]:
            paths[m[1]] = Path(m[2])
    exe = Path(os.environ['CARGO_TARGET_DIR'])/'debug/examples/store_boundaries'
    run('cargo','build','--offline','--locked','-p','exact-game-store',
        '--example','store_boundaries', cwd=game)
    paths['store_boundaries'] = exe
    assert run(exe, cwd=game/'store') == expected, 'public entry results differ from stock'
    refused = []
    replaced = []
    for (binary, case), keys in cases.items():
        cmd = [paths[binary]]
        if case != '-':
            cmd += ['--test-threads=1', '--nocapture', '--exact', case]
        trace = run('env', 'STORE_TEST_PROBE=trace', *cmd, cwd=game/'store')
        if case != '-':
            assert 'test result: ok.' in trace, trace[-300:]
        for tag in keys:
            assert 'K_REACHED '+tag+' ' in trace, (tag, case, trace[-300:])
            fault = run('env', 'STORE_TEST_PROBE='+tag, *cmd, cwd=game/'store', reject=True)
            assert 'K_SKIPPED '+tag in fault and 'panicked at' in fault, (tag, fault[-300:])
            if case != '-':
                assert 'test result: FAILED' in fault, (tag, fault[-300:])
            refused.append(tag)
            if tag in ('store.gs_index_edits', 'store.gs_paged_schema', 'store.gs_prepared_contract', 'ties.gs_load_charges', 'ties.gs_save_charges', 'store.gs_clone_step', 'store.gs_destroy_step', 'store.gs_listed_slot', 'store.gs_register', 'store.gs_transfer', 'store.gs_page_address', 'store.gs_paged_contains', 'store.gs_paged_loan', 'store.gs_paged_write', 'store.gs_paged_publish'):
                fault = run('env', 'STORE_TEST_PROBE=answer:'+tag, *cmd, cwd=game/'store', reject=True)
                assert 'K_REPLACED '+tag in fault and 'test result: FAILED' in fault
                replaced.append(tag)
    return dict(controls=len(cases), rejected=refused, replaced=replaced)
