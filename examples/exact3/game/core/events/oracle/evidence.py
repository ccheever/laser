"""Produce a receipt only from successful builds, comparisons and adapters."""
from pathlib import Path
import csv
import hashlib
import json
import os
import platform
import re
import subprocess

from frames import harvest
import samples
from mutate import library

root = Path(os.environ["E"])


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def pin(key, fallback):
    if key == 'compiler' and (os.getenv('K_PIN') or os.getenv('LASER_PIN')):
        return os.getenv('K_PIN') or os.environ['LASER_PIN']
    p = Path(os.getenv('KPORT', '.')) / (key+'-pin')
    return p.read_text().strip() if p.exists() else os.getenv(key.upper()+'_PIN', fallback)


def exact3_pin():
    if os.getenv('KPORT') and (Path(os.environ['KPORT']) / 'exact3-pin').is_file():
        return (Path(os.environ['KPORT']) / 'exact3-pin').read_text().strip()
    if os.getenv('EXACT3_PIN'):
        return os.environ['EXACT3_PIN']
    tree = Path(os.environ['RUST_TREE'])
    try:
        return subprocess.check_output(['git', '-C', str(tree), 'rev-parse', 'HEAD'],
                                       stderr=subprocess.DEVNULL, text=True).strip()
    except (OSError, subprocess.CalledProcessError):
        lock = tree / 'game/Cargo.lock'
        return digest(lock) if lock.is_file() else 'unknown'


def lean(target):
    data = json.loads(Path(target+'.json').read_text())
    assert data['ok'] and data['verification_mode'] == 'lean4' and data['lean_certify_ok']
    approved = data['lean_approved_sites']
    return dict(approved=approved, residual=data['lean_total_sites'] - approved)


def rust(name):
    log = Path(name+'.log').read_text()
    results = re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored;', log)
    assert 'test result: FAILED' not in log and results
    passed = sum(int(a) for a, b in results)
    assert passed > 0
    return dict(passed=passed, ignored=sum(int(b) for a, b in results), failed=0)


def generated():
    entries = {}
    for line in Path('generated.log').read_text().splitlines():
        m = re.fullmatch(r'generated (\w+) (\d+)(?: accepted (\d+) refused (\d+))?', line)
        if not m:
            continue
        name, total, ok, bad = m.group(1), int(m.group(2)), m.group(3), m.group(4)
        assert total >= 1_000_000, line
        if ok is not None:
            ok_n, bad_n = int(ok), int(bad)
            assert ok_n > 0 and bad_n > 0 and ok_n + bad_n == total, line
            entries[name] = dict(cases=total, accepted=ok_n, refused=bad_n)
        else:
            entries[name] = dict(cases=total)
    expected = {'kind', 'anchors', 'pending', 'hash', 'validate', 'message', 'value', 'contact_admit', 'topic', 'select'}
    assert expected <= entries.keys(), expected - entries.keys()
    return entries


def version(program):
    return subprocess.check_output([program, '--version'], text=True).splitlines()[0]


def check():
    assert Path('events.lsrk').read_text() == library()
    runs = list(harvest())
    assert len(runs) > 0
    import snapshot_corpus
    snapshots = sum(1 for _ in snapshot_corpus.records())
    native_lines = Path('native.log').read_text().strip().splitlines()
    assert native_lines == [f'matched {len(runs)} Rust admissions', f'matched {snapshots} Rust snapshots']
    wasm_lines = Path('wasm.log').read_text().strip().splitlines()
    assert wasm_lines[0] == f'matched {len(runs)} Rust admissions'
    assert wasm_lines[2] == f'matched {snapshots} Rust snapshots' and snapshots > 0
    expected_vectors = len(re.findall(r'(?:VECTOR|SLOT|ANCHOR|TRIM|CAP) ', Path('topics.log').read_text()))
    assert wasm_lines[1] == f'matched {expected_vectors} Rust topic, capsule and contact vectors' and expected_vectors > 0
    vectors = json.loads(Path('replay.json').read_text())
    for name in vectors['refused']:
        assert 'FAIL test_gc_' in Path(name+'.log').read_text()
    private = json.loads(Path('private.json').read_text())
    for name in private['refused']:
        assert f'FAIL test_gc_events_mutant_{name}_' in Path('pending_mutants.log').read_text()
    assert f"{private['tests']}/{private['tests']} passed" in Path('pending_checks.log').read_text()
    total_mutations = len(set(private['refused'] + vectors['refused']))
    assert total_mutations == len(private['refused']) + len(vectors['refused']) > 0
    gen = generated()
    cases = {}
    core = Path('core.log').read_text()
    rust_tree = Path(os.environ['RUST_TREE'])
    for module in ('input', 'input_fixes', 'input_tags'):
        original = rust_tree / 'game/core/tests' / (module+'.rs')
        methods = re.findall(r'^#\[test\]\s+fn (\w+)\(', original.read_text(), re.M)
        assert len(methods) == original.read_text().count('#[test]') > 0
        for method in methods:
            assert f'test {module}::{method} ... ok' in core, method
        cases[module] = len(methods)
    delivery_src = (rust_tree / 'game/core/tests/development_delivery.rs').read_text()
    expected_delivery = delivery_src.count('#[test]')
    cases['development_delivery'] = rust('delivery')['passed']
    assert cases['development_delivery'] == expected_delivery > 0
    original_src = rust_tree / 'game/core/src/input.rs'
    inline = original_src.read_bytes().split(b'mod tools_tests {', 1)[1]
    assert inline in Path('integrated/game/core/src/input.rs').read_bytes()
    inline_count = inline.count(b'#[test]')
    assert inline_count > 0
    assert len(re.findall(r'^test input::tools_tests::\w+ \.\.\. ok$', core, re.M)) == inline_count
    assert vectors['admissions_per_arm'] == len(runs)
    total = private['tests'] + vectors['tests']
    coverage = list(csv.DictReader((root/'coverage.csv').read_text().splitlines()))
    assert len(coverage) == len(set(row['rust_path'] for row in coverage)) > 0
    for row in coverage:
        actual = (rust_tree / row['rust_path']).read_bytes().count(b'\n')
        assert int(row['rust_lines']) == actual, (row['rust_path'], row['rust_lines'], actual)
        for path in row['k_paths'].split():
            assert (root.parent/path).is_file()
    bypass = json.loads(Path('bypass.json').read_text())
    assert bypass and all(isinstance(v, list) and len(v) == 2 for v in bypass.values())
    adapter_queries = rust('adapter-queries')
    adapter_topics = rust('adapter-topics')
    receipt = dict(
        group='events', crate='exact-game-core', entry='./check.sh',
        host=dict(platform=platform.platform(), rust=version('rustc'), clang=version('clang'),
                  node=version('node'), bun=version('bun')),
        compiler_pin=pin('compiler', digest(os.environ['LASER'])),
        exact3_pin=exact3_pin(),
        source_sha256=digest('events.lsrk'), shared_sha256=digest(root.parent/'types.lsrk'),
        rungs={
            '1': dict(commands=[
                'laser verify events.lsrk --lean --target={native64,wasm32} --json',
                'laser build events.lsrk --lean --release --target=native64 --emit-abi abi --static-lib libevents.a',
                'laser build events.lsrk --lean --release --target=wasm32 -o events.wasm'],
                native64=lean('native64'), wasm32=lean('wasm32')),
            '2': dict(commands=[
                'cargo build --offline --locked --release -p exact-game-core --message-format=json',
                './generated',
                'topics --include-ignored --nocapture --test-threads=1',
                'bash oracle/harvest.sh', 'bash oracle/queries.sh',
                './trace', 'node oracle/wasm.mjs', 'bash oracle/private.sh',
                'laser test pending_checks.lsrk --target=native64',
                'laser test pending_mutants.lsrk --target=native64',
                'laser test replay.lsrk --target=native64', 'laser test mutant.lsrk per edit'],
                vector_sha256={f: digest(root/'oracle'/f) for f in ('vectors.lsrk', 'admissions.lsrk', 'pending_cases.lsrk', 'corpus.lsrk', 'admit_corpus.lsrk', 'pending_corpus.lsrk', 'snapshot_corpus.lsrk')},
                kmutate_full=samples.full(),
                generated=gen,
                kmutate=dict(command="kmutate FILE.lsrk --root .. --run 'python3 events/oracle/mutate.py FILE'",
                             source_sha256={m: digest(root/(m+'.lsrk')) for m in samples.modules},
                             **samples.check(Path('mutations'))),
                topics_harness=rust('topics'), query_harness=rust('queries'), harvest=rust('harvest'),
                total_tests=total, total_mutations=total_mutations,
                private_harness=rust('private'), private_vectors=private,
                private_sha256=digest('pending_checks.lsrk'),
                native_admissions=len(runs), wasm_admissions=len(runs), wasm_vectors=expected_vectors, snapshots=snapshots,
                trace_sha256=digest('trace.bin'), snapshots_sha256=digest('snapshots.bin'), replay_sha256=digest('replay.lsrk'),
                arms=['Native -O3', 'ASan/UBSan forced checks', 'Pilot'], **vectors),
            '3': dict(commands=[
                'bash oracle/adapter/test.sh',
                'cargo test --offline --locked -p exact-game-core',
                'cargo test --offline --locked -p exact-game-input',
                'cargo test --offline --locked -p exact-game-core --release --test development_delivery -- --include-ignored',
                'RUSTFLAGS="... --cfg exact_game_two_contacts" cargo test --offline --locked -p exact-game-core --test suite held::',
                'python3 oracle/adapter/skip.py probe'],
                assigned_cases=cases, inline_input_tests=inline_count, core=rust('core'),
                dependent='exact-game-input', dependent_tests=rust('dependent'),
                delivery=rust('delivery'), two_contacts=rust('slots'),
                adapter_queries=adapter_queries, adapter_topics=adapter_topics,
                bypass_refused=len(bypass), bypass_symbols=sorted(bypass),
                scope={r['rust_path']: r['notes'] for r in coverage if r['rung'] == '3'})})
    out_path = Path('evidence.json')
    out_path.write_text(json.dumps(receipt, indent=2, sort_keys=True) + '\n')
    print(f"Receipt in {out_path.resolve()}")
    print(f"Recorded {len(runs)} admissions, {total} tests, {total_mutations} focused mutations, {len(bypass)} K-bypass checks")


if __name__ == '__main__':
    check()
