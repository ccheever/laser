"""A receipt is published only after both suites and byte comparisons succeed."""
import csv
import hashlib
import json
from pathlib import Path
import platform
import re
import subprocess
from samples import samples


def read(name):
    return Path(name).read_text().strip()


def lean(target):
    data = json.loads(read(target + '.json'))
    assert data['ok'] and data['verification_mode'] == 'lean4' and data['lean_certify_ok']
    approved, total = data['lean_approved_sites'], data['lean_total_sites']
    assert 0 < approved <= total
    return dict(approved=approved, total=total, residual=total - approved)


def sha(name):
    return hashlib.sha256(Path(name).read_bytes()).hexdigest()


def rust(name):
    rows = re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored;', read(name))
    assert rows and sum(int(a) for a, _ in rows)
    return dict(passed=sum(int(a) for a, _ in rows), failed=0, ignored=sum(int(b) for _, b in rows))


def parity(name):
    rows = re.findall(r'3-arm parity test [^:]+: (\d+)/(\d+) passed', read(name))
    assert rows and all(a == b and int(a) > 0 for a, b in rows)
    return sum(int(a) for a, _ in rows)


directory = Path(__file__).resolve().parents[1]
core = directory.parent
assert list(samples()) == read(directory / "oracle/mixed.csv").splitlines()
rows = list(csv.DictReader((directory / 'coverage.csv').open()))
assert len({r['rust_path'] for r in rows}) == len(rows) == 6
assert sum(int(r['rust_lines']) for r in rows) == 1080
groups = list(csv.DictReader((core / 'GROUPS.tsv').open(), delimiter='\t'))
for row in rows:
    path = row['rust_path']
    assert [g['group'] for g in groups if path in g['paths'].split(',')] == ['delivery']
    for other in [core / 'coverage.csv', *core.glob('*/coverage.csv')]:
        if other.parent != directory:
            assert path not in {r['rust_path'] for r in csv.DictReader(other.open())}, other
    for source in row['k_paths'].split():
        assert (core / source).is_file()
base = json.loads(read(core / 'evidence.json'))
assert read('rust-version') == read('adapter-version')
assert read('rust-version').startswith('rustc 1.100.1 ')
probe = read('probe.log').splitlines()
assert probe[0] == 'matched runtime name'
assert all(line == 'matched message and cue' for line in probe[1:]) and len(probe)>1
skips = json.loads(read('skip.json'))
assert skips and len(skips)==len(set(skips))
controls = json.loads(read('directions.json'))
assert set(controls) <= set(skips)
assert sorted(controls.values()) == ['compress'] * 2 + ['decompress'] * 3
seed, *samples = read('grammar.log').splitlines()
grammar = {}
for line in samples:
    name, good, bad = line.split()
    assert min(int(good), int(bad)) > 0 and int(good)+int(bad) >= 1_000_000
    grammar[name] = dict(accepted=int(good), refused=int(bad))
assert set(grammar) == {'lz','open_message','open_cue','message_value','cue_value','name','name_words','message_read','cue_read'}
assert seed.startswith('seed ')
base_wasm = int(re.fullmatch(r'(\d+) passed', read('blocks.log').splitlines()[-1])[1])
garden_wasm = int(re.fullmatch(r'(\d+) passed', read('garden-wasm.log').splitlines()[-1])[1])
assert 0 < base_wasm < garden_wasm == parity('garden.log')
assert sha('vectors.lsrk') == sha(directory / 'oracle/vectors.lsrk')
assert sha('edges.lsrk') == sha(directory / 'oracle/edges.lsrk')
assert base['exact3_pin'] == read('exact3-pin')
assert sha(core / 'types.lsrk') == base['shared_sha256']
fixtures = json.loads(read('fixtures.json'))
traces = fixtures.pop('traces')
for name, trace in traces.items():
    assert trace['sha256'] == sha(Path('integrated-trace') / name)
assert rust('stock.log') == rust('integrated.log')
assert rust('stock.log')['ignored'] == 0
def cases(name):
    return sorted(re.findall(r'^test ((?:cues|hash|roll_at)::\S+) \.\.\. ok$', read(name), re.M))
assert cases('stock.log') == cases('integrated.log')
assert len(cases('stock.log')) == rust('stock.log')['passed']
assert fixtures['tests'] == parity('folds.log')
wasm = json.loads(read('wasm.json'))
assert wasm == dict(tests=parity('replay.log'), folds=fixtures['unique_folds'])
mutations = int(re.fullmatch(r'rejected (\d+) mutations', read('mutations.log'))[1])
assert mutations > 0
# Each suite is run by Cargo in fail-fast mode. Counts vary by host.
assert all(rust(p + '.log')['passed'] > 0 for p in ('exact-game-core','exact-game-drift'))
totals = json.loads(read('owner.log').removeprefix('owner '))
assert len(totals) == 6
owner = dict(zip(['clone', 'restore', 'take', 'discard', 'message', 'cue'], totals))
assert sum(owner.values()) == 1_000_000 and min(owner.values()) > 0
assert sum(s.startswith('pending_') for s in skips) == 11
pending = parity('pending.log')
assert pending == 15
assert pending == int(re.fullmatch(r'(\d+) passed', read('pending-wasm.log').splitlines()[-1])[1])
assert read('pending/pending.lsrk').endswith(read(directory / 'pending.lsrk'))
receipt = {
    'group': 'delivery',
    'compiler_pin': read('compiler-pin'),
    'exact3_pin': read('exact3-pin'),
    'entry': './check.sh',
    'host': dict(system=platform.system(), machine=platform.machine(),
                 release=platform.release(), rust=read('rust-version'),
                 adapter_rust=read('adapter-version'), bun=read('bun-version'),
                 node=subprocess.check_output(['node', '--version'], text=True).strip()),
    'join_sha256': sha('gc.lsrk'),
    'base': dict(evidence='../evidence.json', rows=['src/chance.rs', 'src/save/lz.rs', 'tests/roll_at.rs'],
                 samples_sha256=sha(core / 'oracle/base/samples.txt'), shared_sha256=base['shared_sha256']),
    'rungs': {
        '1': dict(commands=[
            'python3 oracle/owner.py $out (GcPending --owner --release --lean)',
            'laser verify gc.lsrk --lean --target={native64,wasm32} --json',
            'laser build gc.lsrk --lean --release --target=native64 --emit-abi abi --static-lib libgc.a',
            'laser build gc.lsrk --lean --release --target=wasm32 -o gc.wasm',
            'laser verify tests.lsrk --lean --target=native64 --json'],
            owner=lean('pending-verify'),
            owner_source=sha('pending/pending.lsrk'), owner_fields=sha('pending/fields.lsrk'),
            native64=lean('native64'), wasm32=lean('wasm32'), tests=lean('tests')),
        '2': dict(commands=[
            'cargo build --offline --locked -p exact-game-core -p exact-game-store',
            './record > vectors.lsrk', 'cmp vectors.lsrk and edges.lsrk with committed Rust answers',
            'bash oracle/grammar.sh $out', 'bash oracle/compare.sh $out',
            'FAULT_NATIVE=1 bash delivery/oracle/fault.sh pending', 'bash delivery/oracle/fault.sh pending',
            'bash delivery/oracle/fault.sh garden (laser test)', 'bash delivery/oracle/fault.sh base (Lean Wasm and Node)', 'laser test replay.lsrk --target=native64',
            'bash oracle/fixtures.sh $out stock', 'python3 oracle/folds.py',
            'bash oracle/wasm.sh', 'bash delivery/oracle/fault.sh garden-wasm', 'python3 oracle/mutate.py'],
            owner_native=owner, owner_seed=0x387a024fb993601b, owner_parity=pending, owner_wasm=pending,
            generated_native=dict(seed=int(seed.split()[1]), inputs=grammar),
            files=[r['rust_path'] for r in rows if int(r['rung']) >= 2],
            arms=['native-O3', 'forced checks with ASan/UBSan', 'Pilot'],
            base_tests=parity('garden.log'), base_wasm=base_wasm, with_garden_wasm=garden_wasm,
            edges_sha256=sha('edges.lsrk'), replay_tests=parity('replay.log'), vectors_sha256=sha('vectors.lsrk'),
            mixed_samples_sha256=sha(directory / "oracle/mixed.csv"),
            fixture_tests=rust('stock.log'), folds=fixtures, fold_sha256=sha('folds.bin'),
            wasm=wasm, mutations_rejected=mutations, mutations_survived=0),
        '3': dict(commands=[
            'bash oracle/adapter/test.sh $out', 'bash oracle/adapter/directions.sh $out',
            'cargo build --offline --locked -p exact-game-data',
            'RUSTC_BOOTSTRAP=gc_names rustc --edition 2021 --crate-name gc_names --crate-type rlib oracle/adapter/names.rs (adapter only)',
            'cargo test --offline --locked -p exact-game-core',
            'cargo test --offline --locked -p exact-game-drift',
            'cargo test --offline --locked -p exact-game-core --test suite -- --include-ignored cues:: hash:: roll_at::',
            'cargo run --offline --locked -p exact-game-core --example gc_delivery_probe',
            'python3 oracle/adapter/skip.py $out $probe',
            'diff -qr stock-trace integrated-trace'],
            public_comparisons=1+2*(len(probe)-1), skipped_calls_rejected=skips,
            one_sided_rust_controls=controls,
            files=[r['rust_path'] for r in rows if int(r['rung']) >= 3],
            core=rust('exact-game-core.log'), dependent='exact-game-drift',
            dependent_tests=rust('exact-game-drift.log'), assigned=rust('integrated.log'),
            total={k: sum(t[k] for t in traces.values()) for k in ('messages', 'cues', 'takes')},
            matching_traces=traces)
    }
}
print(json.dumps(receipt, indent=2))
