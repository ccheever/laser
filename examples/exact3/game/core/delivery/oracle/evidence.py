"""A receipt is published only after both suites and byte comparisons succeed."""
import ast
import csv
import hashlib
import json
from pathlib import Path
import platform
import re
import subprocess
from samples import samples
from detached_audit import hashes
from registered_inputs import inputs
from registered import modules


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
assert set(grammar) == {'lz','open_message','open_cue','message_value','cue_value','name','name_words','message_read','cue_read',
                        'capture_message','capture_cue'}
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
pending_calls = {'new', 'create', 'restart', 'start', 'message', 'cue', 'describe', 'digest',
                 'read:message', 'read:cue', 'install:message', 'install:cue'}
assert {'pending_' + key for key in pending_calls} == {s for s in skips if s.startswith('pending_')}
pending = parity('pending.log')
assert pending == 15
assert pending == int(re.fullmatch(r'(\d+) passed', read('pending-wasm.log').splitlines()[-1])[1])
# The production owner combines both field lists and both original method
# sets. Neither standalone session body is generated by the adapter.
combined = read('pending/pending.lsrk')
for unit in ('pending','detached'):
    fields, methods = read(directory/(unit+'.lsrk')).split('owner Gc'+unit.title()+':\n')[1].split('\n\tfn ',1)
    assert fields in combined and '\n\tfn ' + methods in combined
# The stock oracle compares the full named declarations. Its three
# save headers must also match the portable mutation fixtures.
custom, *shapes, generated = read('registered.log').splitlines()
bad, good = json.loads(custom.removeprefix('custom '))
assert min(bad, good)>0 and bad+good == 1_000_000
wires = re.findall(r'^const GC_WIRE_\w+: Slice\[u8\]=(b".*")$', read(directory/'oracle/registered_cases.lsrk'), re.M)
assert len(shapes) == len(wires) == 3
assert [ast.literal_eval(w) for w in wires] == [bytes(json.loads(row.removeprefix('shape '))) for row in shapes]
imports = {}
for name in modules:
    provider = 'shared/' + name
    unit = 'payload' if name == 'payloadread.lsrk' else 'registered'
    assert sha(core/provider) == sha(Path(unit)/name)
    imports[provider] = sha(core/provider)
for unit in ('registered','payload'):
    assert sha(f'{unit}/{unit}.lsrk') == sha(directory/(unit+'.lsrk'))
counts = json.loads(generated.removeprefix('totals '))
assert len(counts) == 15 and all(min(pair)>0 for pair in counts)
assert sum(map(sum, counts[:12])) == sum(map(sum, counts[12:])) == 1_000_000
tags = 'bool u8 u16 u32 u64 i8 i16 i32 i64 f32 f64 text message key cue'.split()
registered = {name:dict(accepted=yes, refused=no) for name, (no,yes) in zip(tags, counts)}
sweep = json.loads(read(directory/'oracle/registered-sweep.json'))
assert sweep['compiler_pin'] == read('compiler-pin')
registered_current = sweep['inputs'] == inputs(Path('payload'))
assert registered_current, 'registered mutation inputs changed'
for name in ('delivery/registered.lsrk', 'delivery/payload.lsrk'):
    trial = sweep['results'][name]
    assert trial['sha256'] == sweep['inputs'][name]
    assert 0 < trial['seeded'] <= 40 and trial['seeded'] == trial['refused'] + trial['equivalent']
mail = json.loads(read(directory/'oracle/detached-sweep.json'))
assert mail['compiler_pin'] == read('compiler-pin')
assert mail['inputs'] == hashes(Path('detached'))
assert mail['seeded'] == mail['refused'] > 0
assert sha('detached/mail.lsrk') == sha(core/'shared/mail.lsrk')
assert sha('detached/detached.lsrk') == sha(directory/'detached.lsrk')
assert read('detached/transfer.lsrk').endswith(read(directory/'detached.lsrk').split('\n\n', 1)[1])
mail_cases = parity('detached-native.log')
assert mail_cases == int(re.fullmatch(r'(\d+) passed', read('detached-wasm.log').splitlines()[-1])[1])
mail_subs = json.loads(read('detached-substitutions.json'))
mail_calls = {'detached_' + k for k in ('start','finish','capture_full','capture_cut',
              'prefix_message','prefix_cue','remaining_message','remaining_cue')}
assert mail_calls == {s for s in skips if s.startswith('detached_')}
assert set(mail_subs) == mail_calls
assert len(set(mail_subs)) == len(mail_subs)
proofs = re.findall(r'LEAN (\d+)/(\d+)', read('registered/build.log'))
assert len(proofs)==2 and all(0 < int(a) <= int(b) for a,b in proofs)
def sites(pair):
    approved, total = map(int, pair)
    return dict(approved=approved,total=total,residual=total-approved)
payload_proofs = re.findall(r'LEAN (\d+)/(\d+)', read('payload/build.log'))
assert len(payload_proofs)==2 and all(0 < int(a) <= int(b) for a,b in payload_proofs)
payload_cases = parity('payload-native.log')
assert payload_cases == int(re.fullmatch(r'(\d+) passed', read('payload-wasm.log').splitlines()[-1])[1])
record_cases = parity('registered-native.log')
assert record_cases == int(re.fullmatch(r'(\d+) passed', read('registered-wasm.log').splitlines()[-1])[1])
substitutions = json.loads(read('substitutions.json'))
expected = {'read_'+tag for tag in tags} | {op+'_'+tag for tag in tags[12:] for op in ['size','write','skip','shape']} | {'custom', 'custom_end'}
assert set(substitutions) == expected and len(substitutions)==len(expected)
assert {'registered_'+key for key in expected} <= set(skips)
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
            'python3 oracle/registered.py $out (shared Data imports, native64 and wasm32 --lean)',
            'python3 oracle/detached.py $out (GcDetached --owner --release --lean)',
            'python3 oracle/owner.py $out (GcPending --owner --release --lean)',
            'laser verify gc.lsrk --lean --target={native64,wasm32} --json',
            'laser build gc.lsrk --lean --release --target=native64 --emit-abi abi --static-lib libgc.a',
            'laser build gc.lsrk --lean --release --target=wasm32 -o gc.wasm',
            'laser verify tests.lsrk --lean --target=native64 --json'],
            payload=dict(source=sha('payload/payload.lsrk'),
                         imports={f:h for f,h in sweep['inputs'].items()
                                  if f.startswith('generated/') or f == 'shared/payloadread.lsrk'},
                         native64=sites(payload_proofs[0]), wasm32=sites(payload_proofs[1])),
            registered=dict(source=sha('registered/registered.lsrk'),
                            imports={f:h for f,h in imports.items() if f != 'shared/payloadread.lsrk'},
                            native64=sites(proofs[0]), wasm32=sites(proofs[1])),
            detached=dict(owner=lean('detached/verify'), source=sha('detached/transfer.lsrk'),
                          inputs=mail['inputs']),
            owner=lean('pending-verify'),
            owner_source=sha('pending/pending.lsrk'), owner_fields=sha('pending/fields.lsrk'),
            native64=lean('native64'), wasm32=lean('wasm32'), tests=lean('tests')),
        '2': dict(commands=[
            'cargo build --offline --locked -p exact-game-core -p exact-game-store',
            './record > vectors.lsrk', 'cmp vectors.lsrk and edges.lsrk with committed Rust answers',
            'bash detached_test.sh native and wasm (staged mail graph)',
            'bash oracle/registered.sh $out', 'FAULT_NATIVE=1 bash delivery/oracle/fault.sh registered',
            'bash delivery/oracle/fault.sh registered',
            'FAULT_NATIVE=1 bash delivery/oracle/fault.sh payload', 'bash delivery/oracle/fault.sh payload',
            'bash oracle/grammar.sh $out', 'bash oracle/compare.sh $out',
            'FAULT_NATIVE=1 bash delivery/oracle/fault.sh pending', 'bash delivery/oracle/fault.sh pending',
            'bash delivery/oracle/fault.sh garden (laser test)', 'bash delivery/oracle/fault.sh base (Lean Wasm and Node)', 'laser test replay.lsrk --target=native64',
            'bash oracle/fixtures.sh $out stock', 'python3 oracle/folds.py',
            'bash oracle/wasm.sh', 'bash delivery/oracle/fault.sh garden-wasm', 'python3 oracle/mutate.py'],
            detached=dict(native_parity=mail_cases, wasm=mail_cases, refused=mail['refused'],
                          sweep=sha(directory/'oracle/detached-sweep.json')),
            payload=dict(native_parity=payload_cases, wasm=payload_cases,
                         seed=0x8cc107b2fa61e575, accepted=good, refused=bad),
            registered=dict(native=registered, sweep=sha(directory/'oracle/registered-sweep.json'),
                            sweep_current=registered_current, sweep_totals=sweep['totals'], skips=sum(map(sum, counts[12:])),
                            seed=0x76ecba28792b243d, writes=sum(map(sum, counts[12:])),
                            native_parity=record_cases, wasm=record_cases),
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
            detached_substitutions_rejected=mail_subs,
            registered_substitutions_rejected=substitutions,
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
