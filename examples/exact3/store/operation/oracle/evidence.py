"""Publish only a complete, passing lane run. Derive counts from fresh outputs."""
import hashlib
import json
import os
import platform
import re
import sys
from pathlib import Path

sys.dont_write_bytecode = True
from batches import batches as expected_batches, frames
from tools import identity
from sweeps import verified
from build_sweeps import verify_build_samples
from results import allocation_refused, completed

s = Path(os.environ['S'])
arms = ['native-o3', 'native-asan-ubsan', 'pilot']


def log(name):
    return (s/name).read_text()


def approved(name):
    report = log(name)
    good, total, left = map(int, re.search(
        r'(\d+)/(\d+) CheckIr sites approved by Lean, (\d+) residual', report).groups())
    assert good + left == total and good
    return dict(approved=good, residual=left,
                no_alloc=report.count('certify no_alloc (compiler checks passed)'))


def suite(name):
    report = log(name)
    assert 'test result: FAILED' not in report
    return sum(map(int, re.findall(r'test result: ok. (\d+) passed; 0 failed; 0 ignored', report)))


def passed(result, filename):
    completed(result, s/filename)
    assert result['ok'] and result['arms'] == arms and not result['failed']
    return result['passed']


counts = {}
digest = hashlib.sha256()
for path in sorted((s/'vectors').iterdir()):
    digest.update(path.read_bytes())
    counts[path.name] = [0, 0]
    for frame in frames(path):
        counts[path.name][frame[0]] += 1
actual = {line.split()[1].replace('::', '_') for line in log('replog').splitlines()
          if line.startswith('test ') and line.endswith(' ... ok')}
host = {'seeded_counting_allocator_detects_an_allocation',
        'form_runtime_manifest_has_no_dependencies', 'form_seeded_manifest_guard_checks_target_dependencies'}
assert actual - host == set(counts) and len(actual) == 35
assert {p.name for p in (s/'cases').iterdir()} == set(counts)
decodes, evaluations = map(sum, zip(*counts.values()))
batches = {}
for line in log('full.log').splitlines():
    if line.strip():
        index, length, result = line.split(maxsplit=2)
        assert int(index) not in batches
        batches[int(index)] = (int(length), passed(json.loads(result), f'batch{index}.lsrk'))
assert sorted(batches) == list(range(len(batches)))
core_tests = len(re.findall(r'^pub fn test_op_', log('op.lsrk'), re.M))
chunks = sum(passed_tests - core_tests for _, passed_tests in batches.values())
for i, batch in enumerate(expected_batches()):
    size = parts = 0
    for frame in batch:
        if size + len(frame) > 10000 and size:
            parts += 1
            size = 0
        size += len(frame)
    assert batches[i] == (len(batch), core_tests + parts + 1)
assert len(batches) == i + 1
assert sum(n for n, _ in batches.values()) == decodes + evaluations == 980516
focused = passed(json.loads(log('all.json')), 'all.lsrk')
schema = passed(json.loads(log('schema.json')), 'schema_tests.lsrk')
codegen = passed(json.loads(log('codegen.json')), 'codegen_tests.lsrk')
generated_source = (s/'generated.rs').read_bytes()
assert generated_source == (s/'operation.rs').read_bytes()
assert json.loads(log('codegen_mutation.json'))['failed'] >= 2
assert any(row['test'] == 'test_op_codegen_limit_capacity'
           for row in json.loads(log('limit_mutation.json'))['failures'])
wasm = json.loads(log('wasm.json'))
assert focused == wasm['passed'] == 60 and schema == 25
assert wasm['loans'] == len(counts) and wasm['capacity'] == 24900
assert 'FixedArray[u8,24900]' not in log('wasm_focus.lsrk')
good, total = map(int, re.search(r'LEAN (\d+)/(\d+)', log('wasm.log')).groups())
wasm.update(approved=good, residual=total-good)
mutants = {}
full = {}
for row in log('mutation.log').splitlines():
    name, failed, *families = row.split()
    assert name not in mutants
    mutants[name] = int(failed)
    if families:
        full[name] = families
assert set(mutants) == {row.split()[0] for row in Path('oracle/mutations.tsv').read_text().splitlines()}
assert all(n > 0 or name in full for name,n in mutants.items())
assert all(mutants[k] > 0 for k in ('n1_drift', 'n2_code', 'n3_unique', 'n4_reply', 'strict_plus', 'm3', 'm8b', 'm10', 'm11'))
assert set(full) >= {'a09_group','a11_text'}
assert len([name for name in mutants if re.match(r'a\d\d_', name)]) == 20
assert json.loads(log('schema_mutation.json'))['failed']
assert json.loads(log('capacity_mutation.json'))['failed'] == 10
assert allocation_refused(log('alloc.log'))
hex_cases, generated = log('hex.log').splitlines()
assert hex_cases == 'hex: 256 encodes + 1024 decodes'
forms, receipts = map(int, re.fullmatch(r'generated: (\d+) forms \+ (\d+) receipts', generated).groups())
assert min(forms, receipts) >= 1_000_000
assert suite('cargo.log') == suite('own.log') == 33 and suite('replog') == 35
assert suite('dependent.log') == 19
entries = json.loads(log('entry-controls/refused.json'))
assert len(entries) == 13 and {'op_to_hex', 'op_from_hex'} <= set(entries)
for name, test in entries.items():
    assert f'test {test} ... ok' in log(f'entry-controls/{name}-False.log')
    assert f'test {test} ... FAILED' in log(f'entry-controls/{name}-True.log')
negative = json.loads(log('negative.json'))
assert set(negative) == {'probe_id','op_probe','op_diff','op_checked'}
for name,test in negative.items():
    assert f'test {test} ... FAILED' in log(f'{name}_negative.log')
for mode in ('reference','adapter'):
    assert suite(f'edges-{mode}.log') == 4
    assert log(f'boundary-{mode}.log').strip() == '16 boundary cases passed'
    assert len(log(f'wide-{mode}.log').splitlines()) == 6
assert log('wide-reference.log') == log('wide-adapter.log')
tools = json.loads(log('tools.json'))
assert tools == identity(), 'toolchain changed during the run'
report = {
    'crate': 'exact-operation',
    **tools,
    'base_snapshot': Path('vendor/base/SNAPSHOT').read_text().strip(),
    'exact3_pin': os.environ['EXACT3_PIN'],
    'host': dict(system=platform.platform(), machine=platform.machine()),
    'command': './check.sh',
    'rungs': {
        '1': {
            'commands': ['python3 oracle/tools.py', 'python3 ../../base/refresh.py vendor/base', 'bash join.sh', 'laser build $S/{table,op,operation}.lsrk --release --lean --target=native64 --emit-abi <output> (each)'],
            'table': approved('table.log'), 'op': approved('build'),
            'operation_with_bridge': approved('integrate.log'),
        },
        '2': {
            'commands': [
                'cargo test --offline --locked --release -p exact-operation',
                'cargo test --no-run --offline --locked --release -p exact-operation --message-format=json',
                'python3 oracle/artifacts.py', 'compare oracle/hex.rs', 'bash oracle/replay.sh',
                'laser test $S/all.lsrk --target=native64 --json',
                'python3 oracle/batches.py (laser test $S/batchN.lsrk --json)',
                'python3 oracle/mutate.py', 'python3 oracle/table.py', 'python3 oracle/codegen.py',
                'laser build $S/wasm_focus.lsrk --target=wasm32 --release --lean -o $S/all.wasm',
                'node oracle/wasm.js $S/all.wasm',
            ],
            'reference_tests': suite('cargo.log'), 'instrumented_tests': suite('replog'),
            'host_only': sorted(host), 'native_hex_comparisons': 1280, 'arms': arms,
            'native_generated_forms': forms, 'native_generated_receipts': receipts,
            'schema_tests': schema, 'rust_table_constants': 32, 'codegen_tests': codegen,
            'rust_source_bytes': len(generated_source),
            'rust_source_sha256': hashlib.sha256(generated_source).hexdigest(),
            'build_sweeps': verify_build_samples(),
            'focused_tests': focused, 'wasm32_focused': wasm,
            'batches': len(batches), 'chunk_tests': chunks, 'frames': decodes+evaluations,
            'corpus_sha256': digest.hexdigest(), 'decode_and_execution_counts': counts,
            'decode': decodes, 'execution': evaluations,
            'full_native_mutant_failures': dict(sorted(full.items())),
            'agent_sweep_refused': verified('agent'),
            'audit_edits': sum(bool(re.match(r'(a\d\d_|n[1-4]_|m\d)', name)) for name in mutants), 'rejected_mutants': len(mutants)+5, 'failed_tests_by_source_edit': dict(sorted(mutants.items())),
            'other_mutants': ['retired tag collision', 'unchecked capacities', 'enum read dispatch', 'limit emission capacity', 'allocation in certified decoder'],
        },
        '3': {
            'commands': [
                'bash oracle/adapter/run.sh', 'bash oracle/adapter/extra.sh',
                'python3 oracle/adapter/negative.py', 'python3 oracle/adapter/entries.py',
                'cargo test --target-dir $S/integrated-target --release --offline --locked -p exact-operation -- --test-threads=1',
                'cargo test --target-dir $S/integrated-target --offline --locked -p exact-agent-mcp -- --test-threads=1',
            ],
            'negative_controls': negative,
            'adapter_entries': len(entries), 'entry_faults_refused': entries,
            'large_input_comparisons': 6, 'raw_boundary_checks': 16,
            'adapter_edge_tests': suite('edges-adapter.log'),
            'exact-operation': suite('own.log'), 'exact-agent-mcp': suite('dependent.log'),
        },
    },
}
Path('evidence.json').write_text(json.dumps(report, indent=2) + '\n')
print(f'{decodes} decodes, {evaluations} executions, {len(mutants)+5} mutants rejected, {len(negative)} integration controls rejected')
