"""Collect only completed checks. Called as the final step of check.sh."""
import json
import os
from pathlib import Path
import platform
import re

scratch = Path(os.environ['S'])

def read(name):
    return (scratch / name).read_text()

def parity(name):
    matched, total = map(int, re.search(r'(\d+)/(\d+) passed', read(name)).groups())
    assert matched == total > 0
    return total

def passed(name):
    return list(map(int, re.findall(r'test result: (?:ok|FAILED)\. (\d+) passed', read(name))))

pin = read('compiler-pin').strip()
assert re.fullmatch(r'[0-9a-f]{40}', pin)
proofs = json.loads(read('proofs.json'))
assert proofs == json.loads(Path('oracle/proof-baseline.json').read_text())
assert pin == proofs['pin']
assert 'laser_test_ce_redirect' in read('redirect-tests.log')
assert re.match(r'^verify .*: PROVED ', read('verify.log'))
guards = read('guards.log').splitlines()
assert [line.split()[0] for line in guards] == read('expected-guards').split()
assert all(re.search(r' (test_\w+|group \d+ row \d+)$', line) for line in guards)
skip = read('skipped.log').splitlines()
assert int(skip[0].split()[0]) > 0 and skip[1] == 'refused skip-K facade'
bound, bound_refused, bound_survived = map(int, re.search(r'^each binding: (\d+) skipped one at a time, (\d+) refused, (\d+) survived', read('skipped.log'), re.M).groups())
entries, entries_refused, entries_plain, entries_unexpected = map(int, re.search(r'^each entry: (\d+) facade entries skipped one at a time, (\d+) refused, (\d+) equal to their skip on the whole domain \(entries.tsv\), (\d+) unexpected', read('skipped.log'), re.M).groups())
assert bound == bound_refused > 0 and bound_survived == 0
assert entries == entries_refused + entries_plain and entries_unexpected == 0 and entries > 0
stock_ran, stock_failed = (len(read(f'stock.{k}').split()) for k in ('ran', 'failed'))
suites = read('suites.log').splitlines()
settings = read('settings.log').splitlines()
assert sum('wide-field traces equal' in line for line in settings) == 2
sweeps = {k:int(v) for k,v in re.findall(r'^(angles|unicode|wire|parseNumber|dates|native_props) (\d+) ', read('direct.log'), re.M)}
assert set(sweeps)=={'angles','unicode','wire','parseNumber','dates','native_props'}
assert min(sweeps.values())>=1000000 and sweeps['unicode']==0x110000-(0xe000-0xd800)
vectors = json.loads(read('replayed.json'))
faults = [line for line in read('fault.log').splitlines() if line.startswith('refused ')]
assert len(faults)==int(read('expected-faults')) and 'miss ' not in read('fault.log')
integrated = passed('adapter.log')
live = int(read('compare.log').split()[0])
shared_rows, shared_tests = map(int, re.match(r'shared (\d+) rows in (\d+) tests', read('shared-cases.log')).groups())
assert parity('shared-replay.log') == shared_tests > 0 and 'shared' not in vectors
assert live == sum(vectors.values()) + shared_rows
reference = [n for n in passed('rust-tests.log') if n]
assert reference and integrated[2:] == reference + [n for n in integrated[2+len(reference):] if n == 0]
assert all(integrated[:2])
traces = read('reference-fields')
assert traces and traces == read('linked-fields')
for test in re.findall(r'^fn (audit_\w+)\(\) \{', Path('oracle/adapter/abi.rs').read_text(), re.M):
    for log in ('rust-tests.log', 'adapter.log'):
        assert f'test {test} ... ok' in read(log), (test, log)
assert parity('core.log') == len(read('wasm-tests.log').splitlines())
def declared(path):
    return len(re.findall(r'^(?:pub )?fn test_\w+\(\) -> bool:', Path(path).read_text(), re.M))
for log, path in (('shared-eval.log', 'shared/eval_example_test.lsrk'), ('shared-redirect.log', 'shared/redirect_example_test.lsrk')):
    assert parity(log) == declared(path) > 0, (log, path)
assert parity('redirect-parity.log') == len(read('redirect-tests.log').splitlines())
report = dict(
    compiler_pin=pin, rustc=read("rust-version").strip(), rust_pin='fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f',
    host=platform.platform(), rungs={
        '1': dict(base=read('base.log').splitlines(), commands=['python3 oracle/base.py', 'python3 oracle/proofs.py',
            'laser verify ce.lsrk --target=native64 --lean',
            'laser build ce.lsrk --target=native64 --release --lean --emit-abi out --static-lib out/libce.a',
            'laser build ce.lsrk --target=wasm32 --release --lean --wasm-ld-arg -zstack-size=1048576 -o ce.wasm',
            'node oracle/wasm.js ce.wasm', 'source oracle/redirect.sh'],
            **proofs['core'],
            redirect=dict(**proofs["redirect"], wasm=read('redirect-wasm.log').splitlines()[0], tests=len(read('redirect-tests.log').splitlines())),
            wasm=read('wasm.log').splitlines()[0],
            wasm_tests=len(read('wasm-tests.log').splitlines())),
        '2': dict(commands=[
            'laser test redirect.lsrk --target=native64', 'python3 oracle/share.py --check', 'laser test shared/eval_example_test.lsrk --target=native64', 'laser test shared/redirect_example_test.lsrk --target=native64', 'rustc --edition=2021 -O oracle/debug_table.rs and compare generated ranges', 'source oracle/collect.sh', 'python3 oracle/corpus.py', 'python3 oracle/shared_cases.py', 'laser test shared-cases/cases_test.lsrk --target=native64',
            'python3 oracle/suite.py run stock RUST_TREE -- cargo test -p exact-core-eval -p exact-core-data --offline --locked --no-fail-fast',
            'python3 oracle/suite.py run rust-tests ref -- cargo test --offline --locked --tests --no-fail-fast',
            'source oracle/run.sh', 'laser test ce.lsrk --target=native64',
            'python3 oracle/replay.py text number quadratic rem lists record bounds wire calls routes traps marks debug link "fmt-*"',
            'laser test replay.lsrk --target=native64', 'python3 -u oracle/mutate.py', 'python3 oracle/guards.py'],
            rust_tests=sum(passed('rust-tests.log')), direct=read('direct.log').splitlines(),
            vectors=vectors, total_vectors=sum(vectors.values()),
            three_arm_redirect=parity('redirect-parity.log'), three_arm_shared=dict(eval=parity('shared-eval.log'), redirect=parity('shared-redirect.log'), replay_tests=parity('shared-replay.log'), replay_rows=shared_rows), three_arm_core=parity('core.log'), three_arm_tests=parity('replay.log'),
            mutations=len(faults), refused=faults, audit_guards=guards, generated=sweeps),
        '3': dict(negative_control=skip, commands=['source oracle/adapter/control.sh', 'source oracle/adapter/run.sh',
                            'python3 oracle/suite.py run adapter adapter -- cargo test --workspace --offline --locked --no-fail-fast -- --test-threads=1',
                            'python3 oracle/suite.py same stock adapter rust-tests', 'source oracle/adapter/settings.sh'],
                  each_binding=dict(skipped=bound, refused=bound_refused),
                  each_entry=dict(entries=entries, refused=entries_refused, equal_to_skip=entries_plain),
                  stock_control=dict(tests=stock_ran, failed=stock_failed), suites=suites, settings=settings,
                  public_field_rows=len(traces.splitlines()), runtime_vectors=live, linked_literals=int(read('adapter/literal_count')),
                  tests=dict(zip(['core-data','inline','format_locales','record','untrusted','abi'],integrated)))})
(scratch / 'evidence.json').write_text(json.dumps(report, indent=2)+'\n')
