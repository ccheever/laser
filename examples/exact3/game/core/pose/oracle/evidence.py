"""Publish a receipt only for a complete, matching run at the pinned sources."""
from pathlib import Path
import csv
import gzip
import hashlib
import json
import os
import platform
import re

here = Path(__file__).resolve().parent
root = here.parent
rust = Path(os.environ["RUST_TREE"])


def read(name):
    return Path(name).read_text()


def load(name):
    return json.loads(read(name))


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def verified(target):
    v = load(target + '.json')
    assert v['ok'] and v['lean_certify_ok'] and v['verification_mode'] == 'lean4'
    n, total = v['lean_approved_sites'], v['lean_total_sites']
    assert 0 < n <= total
    return dict(approved=n, residual=total-n, total=total)


def cargo(log):
    text = read(log)
    assert 'test result: FAILED' not in text
    results = re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored;', text)
    assert results and sum(int(p) for p, _ in results)
    return dict(passed=sum(int(p) for p, _ in results),
                ignored=sum(int(i) for _, i in results), failed=0)


def findings(log):
    text = read(log)
    assert 'test fallback_contract::finding_a_tick_reads_one_generation_of_world_poses ... FAILED' in text
    assert 'test fallback_contract::finding_the_refusal_names_the_world_pose_and_a_fix_that_applies ... ok' in text
    assert 'test result: FAILED. 1 passed; 1 failed' in text
    return next(s for s in text.splitlines() if s.startswith('the tick read the root Pose'))


def count(paths):
    return sum(p.read_bytes().count(b'\n') for p in paths if p.suffix in ('.rs','.py','.sh','.mjs','.lsrk'))


inputs = {}
for line in read(here/'source.sha256').splitlines():
    expected, path = line.split()
    assert digest(rust/path) == expected
    inputs[path] = expected
ledger = list(csv.DictReader((root/'coverage.csv').open()))
assert {row['rust_path'] for row in ledger} == inputs.keys() and len(ledger) == 5
# Group ledgers own the rows. The lead generates its own summary from them.
groups = list(csv.DictReader((root.parent/'GROUPS.tsv').open(), delimiter='\t'))
for group in groups:
    assigned_paths = set(group['paths'].split(','))
    if group['group'] == 'pose':
        assert assigned_paths == inputs.keys()
    else:
        assert assigned_paths.isdisjoint(inputs)
for sibling in [root.parent/'coverage.csv', *root.parent.glob('*/coverage.csv')]:
    if sibling.parent != root:
        assert inputs.keys().isdisjoint(r['rust_path'] for r in csv.DictReader(sibling.open())), sibling
for row in ledger:
    assert int(row['rust_lines']) == (rust/row['rust_path']).read_bytes().count(b'\n')
    assert row['status'] == ('complete' if row['kind']=='src' else 'replayed')
    assert all((root/f).is_file() for f in row['k_paths'].split())

vectors = {name: Path(name+'.bin').read_bytes() for name in ['roots','packets','data']}
for name, data in vectors.items():
    assert gzip.decompress((here/(name+'.bin.gz')).read_bytes()) == data, name
for line in read(here/'samples.hex').splitlines():
    name, i, hexdata = line.split()
    sample = bytes.fromhex(hexdata)
    start = int(i)*len(sample)
    assert vectors[name][start:start+len(sample)] == sample, (name, i)
replay = load('replay.json')
assert replay['packets']*264 == len(vectors['packets'])
assert replay['roots']*88 == len(vectors['roots'])
assert len(vectors['data']) == 17536
assert sum(replay['cases'].values()) == replay['packets']
assert replay['blocks'] == 2+(replay['packets']+63)//64
wasm = read('wasm.log').splitlines()
assert wasm == ['data_vectors 1', f"roots {replay['roots']}", f"packets {replay['packets']}"]
extra = json.loads(read('probe.log').splitlines()[0])
assert extra['ok'] and extra['passed']==1 and extra['failed']==0
world = load('world.json')
assert world['ok'] and world['passed']==1 and world['failed']==0
mutations = load('mutations.json')
assert len(mutations) == len(read('mutations.log').splitlines())
assert {'nan-max','origin-threshold','even-yz','dead-axis-nan','polar-translation'} <= mutations.keys()
codec = load('codec.json')
assert codec['inputs_per_wrapper'] >= 1_000_000 and codec['refused_per_wrapper'] > 0
assert codec['encoded_per_wrapper'] + codec['refused_per_wrapper'] == codec['inputs_per_wrapper']
assert codec['skips'] == 2 * codec['inputs_per_wrapper']
calls = load('calls.json')
assert calls['expectations'] == calls['fallback_rejected'] >= calls['exports'] > 0
complete = {line.split()[0].split('/')[-1]: int(line.split()[1])
            for line in read('complete.log').splitlines()}
total = complete.pop('total')
assert total == sum(complete.values()) and len(complete)==4 and total > 100000
reference = cargo('harvest.log')
assert 'test hier::affine::capture::pose_edge_vectors ... ok' in read('harvest.log')
core = cargo('exact-game-core.log')
dependent = cargo('exact-game-drift.log')
timing = cargo('timing-case.log')
assert timing['passed']==1
failure = findings('reference-findings.log')
assert failure == findings('adapter-findings.log')
tests = {}
via = {
    'fallback_contract::the_cases_sit_where_their_names_say_about_the_old_tolerance':
        'all 37 fixture poses in roots.bin',
    'fallback_contract::an_unnormalized_turn_leaves_the_old_tolerance':
        'step and first crossing in data.bin',
    'fallback_contract::a_watch_on_a_root_world_pose_records_the_transform_write':
        'integrated WorldPose binding and Rust watch',
    'fallback_contract::time_the_fallback_cells':
        'integrated release timing case',
}
assigned = set()
for prefix in ['hier::old_step::', 'hier::compose::', 'fallback_contract::']:
    cases = re.findall(r'^test ('+prefix+r'\S+) \.\.\. (ok|ignored)', read('exact-game-core.log'), re.M)
    tests[prefix] = dict(passed=sum(s=='ok' for _,s in cases), ignored=sum(s=='ignored' for _,s in cases))
    assigned.update(name for name, _ in cases)
assert assigned - replay['cases'].keys() == via.keys()
def results(log):
    return dict(re.findall(r'^test ((?:hier::old_step|hier::compose|fallback_contract)::\S+) \.\.\. (ok|ignored)', read(log), re.M))
harvested = results('harvest.log')
assert harvested == results('exact-game-core.log')
for name in assigned:
    ignored = name.startswith(('fallback_contract::finding_', 'fallback_contract::time_'))
    assert harvested[name] == ('ignored' if ignored else 'ok')

receipt = dict(
    crate='exact-game-core', group='pose', host=platform.platform(),
    compiler=read('compiler-pin').strip(),
    exact3=read('exact3-pin').strip(), rustc=read('rustc-version').strip(),
    compiler_sha256=digest(os.environ['LASER']),
    rust_sources=inputs, source_sha256=digest('pose.lsrk'),
    replay_sha256=digest('replay.lsrk'),
    scaffold_lines=dict(harness=count(here.iterdir()), adapter=count((here/'adapter').iterdir())),
    rung1=dict(commands=[
        'laser verify pose.lsrk --lean --target={native64,wasm32} --json',
        'laser build pose.lsrk --lean --release --target=native64 --emit-abi abi --static-lib libpose.a',
        'laser build pose.lsrk --lean --release --target=wasm32 -o pose.wasm'],
        native64=verified('native64'), wasm32=verified('wasm32'), wasm_bytes=Path('pose.wasm').stat().st_size),
    rung2=dict(commands=[
        'cargo build --offline --locked -p exact-game-core',
        'rustc oracle/roots.rs with harvested cases.rs and cargo dependencies, then ./roots',
        'rustc -O oracle/codec.rs with exact_game_core and libpose.a, then ./codec',
        'bash oracle/harvest.sh', 'python3 oracle/replay.py', 'laser test tests.lsrk --json',
        'laser build replay.lsrk --lean --release --target=native64 --emit-abi full --static-lib libreplay.a',
        'rustc -O oracle/complete.rs with libreplay.a, then ./compare',
        'laser build replay.lsrk --lean --release --target=wasm32 -o replay.wasm',
        'node oracle/wasm.mjs', 'python3 oracle/probe.py', 'bash oracle/world.sh', 'python3 oracle/mutate.py'],
        harvest=reference, arms=world['arms'], joined_world_tests=world['passed'], private_edges=extra['passed'],
        replay=replay, wasm=wasm, generated_codec=codec, data=dict(wrappers=2, length_boundaries=41, values=101,
        turn=int.from_bytes(vectors['data'][17464:17468],'little'), columns=5),
        vector_sha256={k:digest(k+'.bin') for k in vectors},
        retained_samples=len(read(here/'samples.hex').splitlines()),
        native_full_old_step=complete, native_full_calls=total,
        mutations_rejected=len(mutations), mutation_first_mismatch=mutations),
    rung3=dict(adapter_calls=calls, commands=['bash oracle/adapter/check.sh',
        'python3 oracle/adapter/calls.py',
        'cargo test --offline --locked -p exact-game-core',
        'cargo test --offline --locked -p exact-game-drift',
        'cargo test --offline --locked -p exact-game-core --test suite -- --ignored fallback_contract::finding_',
        'cargo test --offline --locked -p exact-game-core --release --test suite -- --ignored fallback_contract::time_the_fallback_cells'],
        core=core, dependent='exact-game-drift', dependent_tests=dependent, assigned_default=tests,
        assigned_without_trace=via,
        ignored_probes=dict(release_timing=timing, refusal_message='passed on both',
            mid_tick='failed on both with identical observation', matched_output=failure)),
    baseline='oracle/bench.csv')
Path('evidence.json').write_text(json.dumps(receipt,indent=2)+'\n')
print(json.dumps(dict(old_step=total, blocks=replay['blocks'], mutations=len(mutations), core=core, drift=dependent)))
