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


def lean(target):
    data = json.loads(Path(target+'.json').read_text())
    assert data['ok'] and data['verification_mode'] == 'lean4' and data['lean_certify_ok']
    approved = data['lean_approved_sites']
    return dict(approved=approved, residual=data['lean_total_sites'] - approved)


def rust(name):
    log = Path(name+'.log').read_text()
    results = re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored;',log)
    assert 'test result: FAILED' not in log and results
    passed = sum(int(a) for a,b in results)
    assert passed>0
    return dict(passed=passed,ignored=sum(int(b) for a,b in results),failed=0)


def version(program):
    return subprocess.check_output([program,'--version'],text=True).splitlines()[0]


def check():
    assert Path('events.lsrk').read_text() == library()
    runs = list(harvest())
    for name in ('native','wasm'):
        assert Path(name+'.log').read_text().strip()==f'matched {len(runs)} Rust admissions'
    vectors=json.loads(Path('replay.json').read_text())
    for name in vectors['refused']:
        assert 'FAIL test_gc_' in Path(name+'.log').read_text()
    private=json.loads(Path('private.json').read_text())
    for name in private['refused']:
        assert f'FAIL test_gc_events_mutant_{name}_' in Path('pending_mutants.log').read_text()
    assert f"{private['tests']}/{private['tests']} passed" in Path('pending_checks.log').read_text()
    assert len(set(private['refused']+vectors['refused']))==38
    assert len(runs)==967
    cases={}
    core=Path('core.log').read_text()
    for module in ('input','input_fixes','input_tags'):
        original=Path(os.environ['RUST_TREE'])/'game/core/tests'/(module+'.rs')
        methods=re.findall(r'^#\[test\]\s+fn (\w+)\(', original.read_text(), re.M)
        assert len(methods)==original.read_text().count('#[test]')>0
        for method in methods:
            assert f'test {module}::{method} ... ok' in core, method
        cases[module]=len(methods)
    cases['development_delivery']=rust('delivery')['passed']
    assert cases['development_delivery']==3
    original_src=Path(os.environ['RUST_TREE'])/'game/core/src/input.rs'
    inline=original_src.read_bytes().split(b'mod tools_tests {', 1)[1]
    assert inline in Path('integrated/game/core/src/input.rs').read_bytes()
    inline_count=inline.count(b'#[test]')
    assert len(re.findall(r'^test input::tools_tests::\w+ \.\.\. ok$', core, re.M))==inline_count==3
    assert vectors['admissions_per_arm']==len(runs)
    total=private['tests']+vectors['tests']
    coverage=list(csv.DictReader((root/'coverage.csv').read_text().splitlines()))
    assert len(coverage)==len(set(row['rust_path'] for row in coverage))==7
    assert sum(int(row['rust_lines']) for row in coverage)==2836
    for row in coverage:
        for path in row['k_paths'].split():
            assert (root.parent/path).is_file()
    receipt=dict(group='events', crate='exact-game-core', entry='./check.sh',
        host=dict(platform=platform.platform(), rust=version('rustc'), clang=version('clang'),
                  node=version('node'), bun=version('bun')),
        compiler_pin=pin('compiler', digest(os.environ['LASER'])),
        exact3_pin=pin('exact3','fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f'),
        source_sha256=digest('events.lsrk'), shared_sha256=digest(root.parent/'types.lsrk'),
        rungs={
            '1':dict(commands=[
                'laser verify events.lsrk --lean --target={native64,wasm32} --json',
                'laser build events.lsrk --lean --release --target=native64 --emit-abi abi --static-lib libevents.a',
                'laser build events.lsrk --lean --release --target=wasm32 -o events.wasm'],
                native64=lean('native64'),wasm32=lean('wasm32')),
            '2':dict(commands=[
                'cargo build --offline --locked --release -p exact-game-core',
                'topics --include-ignored --nocapture --test-threads=1',
                'bash oracle/harvest.sh', 'bash oracle/queries.sh $TMPDIR/harvest-target',
                './trace', 'node oracle/wasm.mjs', 'bash oracle/private.sh',
                'laser test pending_checks.lsrk --target=native64',
                'laser test pending_mutants.lsrk --target=native64',
                'laser test replay.lsrk --target=native64', 'laser test mutant.lsrk per edit'],
                vector_sha256={f:digest(root/'oracle'/f) for f in ('vectors.lsrk','admissions.lsrk')},
                kmutate=dict(command="kmutate FILE.lsrk --root .. --run 'python3 events/oracle/mutate.py FILE'",
                             source_sha256={m:digest(root/(m+'.lsrk')) for m in samples.modules},
                             **samples.check(Path('mutations'))),
                topics_harness=rust('topics'), query_harness=rust('queries'),harvest=rust('harvest'),
                total_tests=total, total_mutations=38,
                private_harness=rust('private'), private_vectors=private,
                private_sha256=digest('pending_checks.lsrk'),
                native_admissions=len(runs),wasm_admissions=len(runs),
                trace_sha256=digest('trace.bin'),replay_sha256=digest('replay.lsrk'),
                arms=['Native -O3','ASan/UBSan forced checks','Pilot'],**vectors),
            '3':dict(commands=[
                'bash oracle/adapter/test.sh',
                'cargo test --offline --locked -p exact-game-core',
                'cargo test --offline --locked -p exact-game-input',
                'cargo test --offline --locked -p exact-game-core --release --test development_delivery -- --include-ignored',
                'RUSTFLAGS="... --cfg exact_game_two_contacts" cargo test --offline --locked -p exact-game-core --test suite held::'],
                assigned_cases=cases, inline_input_tests=inline_count, core=rust('core'), dependent='exact-game-input',dependent_tests=rust('dependent'),
                delivery=rust('delivery'),two_contacts=rust('slots'),
                scope={r['rust_path']:r['notes'] for r in coverage if r['rung']=='3'})})
    (root/'evidence.json').write_text(json.dumps(receipt,indent=2,sort_keys=True)+'\n')
    print(f"Recorded {len(runs)} admissions, {total} tests and 38 refused mutations")


if __name__=='__main__':
    check()
