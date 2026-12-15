"""Publish only after Rust, all batches, both full replays and the adapter ran."""
import ast
import csv
import gzip
import hashlib
import json
import os
import platform
import re
from pathlib import Path
from vectors import d, records

def read(path):
    return (d/path).read_text()

def load(name):
    return json.loads(read(name+'.json'))

def rust_counts(path):
    log = read(path)
    assert 'test result: FAILED' not in log
    passed = sum(map(int, re.findall(r'test result: ok\. (\d+) passed; 0 failed', log)))
    tests = re.findall(r'^test (.+) \.\.\. ok$', log, re.MULTILINE)
    assert len(tests) == passed and passed > 0, path
    return tests

def build(name):
    obj = load(name)
    assert obj['ok'] and obj['verification_mode']=='lean4'
    return dict(approved=obj['lean_approved'], total=obj['lean_total'],
                residual=obj['target_k']['residual_sites'],
                checks_emitted=obj['checks_emitted'], checks_elided=obj['checks_elided'])

def test(name):
    info = load(name)
    assert info['ok'] and info['failed']==0
    assert info['fuel_exhausted']==0
    assert info['arms']==['native-o3','native-asan-ubsan','pilot']
    return info['passed']

counts = load('counts')
gate = load('gate')
assert set(gate['calls']) == set(gate['early_returns_refused'])
assert min(gate['calls'].values())>0 and len(gate['return_rust_missing'])==4
grammar = load('grammar')
assert grammar['cases_per_entry']>=1_000_000
grammar['entries']=['json::parse','json::reply','from_json_text','reply_from_json_text',
    'reply_from_json_slice','reply_reusing','declared::project','declared::array_index',
    'declared::pointer','SlabView::open','decode_rows','from_json','project_json','json::decode',
    'declared::graphql_error','json::encode','to_json','Json::as_f64','Json::text']
scaling = read('scaling.log').splitlines()
assert len(scaling)==6
expected = {int(key): n for key, n in counts['total'].items()}
for path in ('diff.log','san.log'):
    assert ast.literal_eval(read(path)) == expected
omitted = {key: n-counts['pilot'][key] for key,n in counts['total'].items()
           if n!=counts['pilot'][key]}
assert omitted=={} and counts['wide_count']==2 and counts['long_count']==800
assert counts['elements']==2949 and counts['widest_bytes']==38164
# Each direction supplies one 250-member chunk per consecutive key group.
chunk_size = 250
with (d/'shapes.lsrk').open() as src:
    wide_chunks = sum(1 for line in src if line.lstrip().startswith(r'return jv_batch(b"\x02')
                      and line.count(',') == 2*(chunk_size-1))
assert wide_chunks*chunk_size==counts['wide_count']*50000
assert read('value.lsrk')==read('adapter-build/value.lsrk')
root = Path(os.environ['RUST_TREE'])
pinned=root/'js/value'
with open('coverage.csv') as table:
    rows = list(csv.DictReader(table))
assert {r['rust_path'] for r in rows} == {str(f.relative_to(root)) for f in pinned.rglob('*.rs')}
for row in rows:
    assert int(row['rust_lines']) == (root/row['rust_path']).read_bytes().count(b'\n')
    if row['kind']=='test':
        assert row['status']=='replayed'
refusals = read('refusals.log').splitlines()
assert len(refusals)==12
installed=d/'adapter-src/js/value'
for file in (pinned/'tests').rglob('*'):
    if file.is_file():
        assert file.read_bytes()==(installed/file.relative_to(pinned)).read_bytes(), file
for name in ('json','declared','decode'):
    rel=Path('src')/(name+'.rs')
    original=(pinned/rel).read_text()
    assert (installed/rel).read_text().endswith(original[original.rindex('#[cfg(test)]'):]), name
with open('oracle/mutations.tsv') as file:
    sweep = list(csv.DictReader(file,delimiter='\t'))
with open('mutation-survivors.tsv') as file:
    survivors = list(csv.DictReader(file,delimiter='\t'))
assert {item['file'] for item in sweep} == {str(p) for pattern in ('*.lsrk','vendor/base/006/*.lsrk') for p in Path('.').glob(pattern)}
for item in sweep:
    assert int(item['seeded'])==sum(int(item[k]) for k in ('refused','refused_on_replay','equivalent'))
    assert int(item['equivalent'])==sum(r['file']==item['file'] and bool(r['reason']) for r in survivors)
mutations = load('mutations')
assert len(mutations)==33 and all(row['refused'] and row['status']==1 for row in mutations)
oracle = rust_counts('rust.log')
adapter = rust_counts('adapter.log')
ibex = rust_counts('ibex.log')
assert ibex==['ibex_seam_typed_slab_parity_matches_exact_js_value_utf8_and_utf16']
# Cargo can vary the order and number of test binaries by host.
# Match each original test by name before counting the dependent tests.
dependent = adapter.copy()
for name in oracle:
    dependent.remove(name)
assert dependent
cases = [a.decode() for op,a,_,_ in records() if op==0]
names = [x for x in cases if '::' in x]
assert sorted(names)==sorted(name.replace('::tests::', '::') for name in oracle)
verify = load('verify')
assert verify['ok'] and verify['certify_ok'] and verify['verification_mode']=='lean4'
assert (d/'vectors').read_bytes()==(d/'adapter-vectors').read_bytes()
wasm = load('wasm-results')
assert wasm['vectors'] == sum(expected.values())
wasm_build = load('wasm')
assert wasm_build['ok'] and wasm_build['verification_mode']=='lean4'
wasm['build'] = {k:wasm_build[k] for k in ('wasm_bytes','lean_approved','lean_total',
                                           'checks_emitted','checks_elided')}
index_checks = int(read('index.log').split()[0])
groups = {g:test(g) for g in ('tests','writer','reader','shapes','trace')}
evidence = dict(
    crate='exact-js-value', **load('provenance'),
    host=dict(system=platform.platform(), machine=platform.machine(), name=platform.node()),
    entry='./check.sh', release_lto=os.environ['CARGO_PROFILE_RELEASE_LTO'],
    silent_result_scan='python3 oracle/audit.py value.lsrk oracle/abi.lsrk',
    base_snapshot=(d/'snapshot').read_text().strip(),
    coverage_lines={kind:sum(int(r['rust_lines']) for r in rows if r['kind']==kind)
                    for kind in ('src','test')},
    snapshot_check='python3 oracle/snapshot.py',
    unicode_regeneration='rustc --edition 2024 -O oracle/unicode.rs followed by byte comparison',
    sample_sha256=hashlib.sha256(gzip.decompress(Path('oracle/vectors.gz').read_bytes())).hexdigest(),
    module_sha256=hashlib.sha256((d/'value.lsrk').read_bytes()).hexdigest(),
    prior_kmutate_sweep=dict(files=len(sweep), ledger='oracle/mutations.tsv',
        survivors='mutation-survivors.tsv', command="kmutate FILE --root . --run 'python3 -B oracle/fault.py'",
        **{k:sum(int(item[k]) for item in sweep) for k in ('seeded','refused','refused_on_replay','equivalent')}),
    opcode_names={1:'array index', 2:'JSON', 3:'number text', 4:'decode', 5:'reply',
                  6:'encode', 7:'reuse', 8:'slab write', 9:'slab read', 10:'plan',
                  11:'access', 13:'compile layout', 14:'layout', 15:'view',
                  16:'pointer', 17:'projection', 18:'shape equality'},
    rungs={
        '1':dict(commands=['laser verify value.lsrk --lean --target=native64 --json',
                           'laser build value.lsrk --target=native64 --release --lean --emit-abi . --static-lib libjv.a --json'],
                 verified=verify['ok'], certify_ok=verify['certify_ok'], native=build('native'), forced=build('forced')),
        '2':dict(commands=['cargo test --offline --locked --release -p exact-js-value',
                           'python3 oracle/cases.py', 'bash oracle/link.sh harvest', 'run_harvest vectors',
                           'python3 oracle/sample.py', 'python3 oracle/replay.py',
                           'laser test {check,writer,reader}.lsrk --target=native64 --json (each module)',
                           'laser test shapes.lsrk --target=native64 --pilot-fuel 200000000 --json',
                           'laser test trace.lsrk --target=native64 --pilot-fuel 4000000000 --json',
                           'python3 oracle/mutate.py', 'bash oracle/link.sh value', 'run_value vectors',
                           'bash oracle/sanitize.sh'],
                 rust_cases=len(oracle), cases=names,
                 vectors_sha256=hashlib.sha256((d/'vectors').read_bytes()).hexdigest(),
                 native_and_sanitized_each=sum(expected.values()), by_opcode=counts,
                 three_arm_vectors=sum(counts['pilot'].values()),
                 three_arm_tests=groups, tests_passed=sum(groups.values()), failed=0,
                 arms=load('tests')['arms'], missing_pilot_by_opcode=omitted,
                 mutations_refused=len(mutations), mutations=[r['label'] for r in mutations],
                 complete_groups=['declared sources','plans','text decode and ordinary replies','slabs','wide objects','cache trace'],
                 pilot_fuel={name:load(name)['pilot_fuel'] for name in groups},
                 elapsed_ms={name:load(name)['elapsed_ms'] for name in groups},
                 fuel_exhausted=sum(load(name)['fuel_exhausted'] for name in groups),
                 wide_objects=counts['wide_count'], ordered_cache_calls=counts['long_count'],
                 additional_three_arm=dict(wide_object_chunks=wide_chunks,members_per_chunk=chunk_size,
                    distinct_window_rows=counts['elements'], widest_window_bytes=counts['widest_bytes'],
                    widest_window_decodes=2, short_cache_calls=counts['pilot']['7']-counts['long_count']),
                 gaps=[]),
        '3':dict(commands=['bash oracle/adapter/test.sh','bash oracle/adapter/build.sh',
                           'bash oracle/link.sh adapter','cmp vectors adapter-vectors','python3 oracle/refusals.py',
                           'python3 oracle/adapter/gate.py run','bash oracle/link.sh grammar','run_grammar 1000000',
                           'cargo test --release --offline --locked --no-fail-fast -p exact-js-value -p exact-core-fetch',
                           'bash oracle/adapter/ibex.sh',
                           'cargo test --offline --locked -p exact-js-ibex --test ota_fuzz_and_profiles ibex_seam_typed_slab_parity_matches_exact_js_value_utf8_and_utf16 -- --exact'],
                 grammar=grammar, adapter_gate=gate, scaling_samples=scaling,
                 panic_and_precedence_cases=len(refusals), crate_passed=len(adapter)-len(dependent), dependent='exact-core-fetch',
                 dependent_passed=len(dependent), failed=0,
                 additional_dependent='exact-js-ibex', ibex_slab_parity_passed=len(ibex),
                 adapter_lean=build('adapter-build'), adapter_vectors=sum(expected.values()),
                 bypassed=['declared.rs','slab.rs','decode.rs','json.rs','parse.rs','lib.rs'],
                 unmodified_tests_verified=True,
                 rust_glue=['Rust type declarations and handle mirrors','loan and return marshalling',
                            'native reference and iterator lifetimes','test-only instrumentation'],
                 dependent_scope='core-fetch exercises declared selectors. Ibex compares both slab offset units. The crate tests exercise shared handle identity.',
                 whole_crate=True)
    },
    wasm32=dict(commands=['laser build index.lsrk --target=wasm32 --release --lean -o index.wasm',
                          'node oracle/wasm.js index.wasm',
                          'laser build value.lsrk --target=wasm32 --release --lean -o value.wasm --json',
                          'node oracle/wasm-full.js value.wasm vectors'],
                index_passed=index_checks,full_build=True,**wasm)
)
(d/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
print('Recorded',sum(groups.values()),'three-arm tests and',sum(expected.values()),'vectors')
