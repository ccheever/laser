"""Publish only a complete, passing lane run. Derive counts from fresh outputs."""
import hashlib
import json
import os
import platform
import re
import sys
from pathlib import Path

sys.dont_write_bytecode = True
from batches import frames

s = Path(os.environ['S'])
pins = Path(os.environ['KPORT'])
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


def passed(result):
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
assert actual - host == set(counts) and len(actual) == 32
assert {p.name for p in (s/'cases').iterdir()} == set(counts)
decodes, evaluations = map(sum, zip(*counts.values()))
batches = {}
for line in log('full.log').splitlines():
    if line.strip():
        index, length, result = line.split(maxsplit=2)
        assert int(index) not in batches
        batches[int(index)] = (int(length), passed(json.loads(result)))
assert sorted(batches) == list(range(115))
chunks = sum(passed_tests - 6 for _, passed_tests in batches.values())
assert chunks == 28135
assert sum(n for n, _ in batches.values()) == decodes + evaluations == 980494
focused = passed(json.loads(log('all.json')))
schema = passed(json.loads(log('schema.json')))
wasm = json.loads(log('wasm.json'))
assert focused == wasm['passed'] == 36 and schema == 9
good, total = map(int, re.search(r'LEAN (\d+)/(\d+)', log('wasm.log')).groups())
wasm.update(approved=good, residual=total-good)
mutants = {line.split()[0]: int(line.split()[1]) for line in log('mutation.log').splitlines() if line.strip()}
assert len(mutants) == len(Path('oracle/mutations.tsv').read_text().splitlines())
assert all(n > 0 for n in mutants.values()) and json.loads(log('schema_mutation.json'))['failed']
assert 'op_finish failed certify no_alloc' in log('alloc.log')
assert log('hex.log').strip() == 'hex: 256 encodes + 1024 decodes'
assert suite('cargo.log') == suite('own.log') == 33 and suite('replog') == 32
assert suite('dependent.log') == 19
assert log('compiler-pin') == (pins/'compiler-pin').read_text()
report = {
    'crate': 'exact-operation',
    'compiler_pin': log('compiler-pin').strip(),
    'exact3_pin': (pins/'exact3-pin').read_text().strip(),
    'host': dict(system=platform.platform(), machine=platform.machine()),
    'command': './check.sh',
    'rungs': {
        '1': {
            'commands': ['bash join.sh', 'laser build $S/{table,op,operation}.lsrk --release --lean --target=native64 --emit-abi <output> (each)'],
            'table': approved('table.log'), 'op': approved('build'),
            'operation_with_bridge': approved('integrate.log'),
        },
        '2': {
            'commands': [
                'cargo test --offline --locked --release -p exact-operation',
                'compare oracle/hex.rs', 'bash oracle/replay.sh',
                'laser test $S/all.lsrk --target=native64 --json',
                'python3 oracle/batches.py (laser test $S/batchN.lsrk --json)',
                'python3 oracle/mutate.py', 'python3 oracle/table.py',
                'laser build $S/all.lsrk --target=wasm32 --release --lean -o $S/all.wasm',
                'node oracle/wasm.js $S/all.wasm',
            ],
            'reference_tests': suite('cargo.log'), 'instrumented_tests': suite('replog'),
            'host_only': sorted(host), 'native_hex_comparisons': 1280, 'arms': arms,
            'schema_tests': schema, 'rust_table_constants': 32,
            'focused_tests': focused, 'wasm32_focused': wasm,
            'batches': len(batches), 'chunk_tests': chunks, 'frames': decodes+evaluations,
            'corpus_sha256': digest.hexdigest(), 'decode_and_execution_counts': counts,
            'decode': decodes, 'execution': evaluations,
            'rejected_mutants': len(mutants)+2, 'failed_tests_by_source_edit': mutants,
            'other_mutants': ['retired tag collision', 'allocation in certified decoder'],
        },
        '3': {
            'commands': [
                'bash oracle/adapter/run.sh',
                'cargo test --target-dir $S/integrated-target --release --offline --locked -p exact-operation -- --test-threads=1',
                'cargo test --target-dir $S/integrated-target --offline --locked -p exact-agent-mcp -- --test-threads=1',
            ],
            'exact-operation': suite('own.log'), 'exact-agent-mcp': suite('dependent.log'),
        },
    },
}
Path('evidence.json').write_text(json.dumps(report, indent=2) + '\n')
print(f'{decodes} decodes, {evaluations} executions, {len(mutants)+2} mutants rejected')
