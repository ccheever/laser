"""Summarize successful gates and preserve failed integration checks."""
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import sys

s = Path(sys.argv[1])
piece = Path.cwd().name == 'piece-table'


def read(name):
    return (s / name).read_text()


def load(name):
    return json.loads(read(name))


def suites(name):
    log = read(name)
    counts = re.findall(r'^test result: \S+ (\d+) passed; (\d+) failed;', log, re.M)
    assert counts, log[-500:]
    return dict(suites=[dict(passed=int(p), failed=int(f)) for p, f in counts if int(p)+int(f)],
                passed=sum(int(p) for p, _ in counts),
                failed=sum(int(f) for _, f in counts),
                failures=sorted(re.findall(r'^test (.*?) \.\.\. FAILED$', log, re.M)))


def sites(approved, total):
    return dict(approved=approved, total=total, residual=total-approved)


build = load('build.json')
assert build['ok'] and build['verification_mode'] == 'lean4'
verified = {}
for target in ['native64', 'wasm32']:
    v = load(target+'.json')
    verified[target] = dict(approved=v['lean_approved_sites'], total=v['lean_total_sites'],
                            residual=v['lean_total_sites']-v['lean_approved_sites'])
    assert v['ok'] and v['certify_ok'] and v['verification_mode'] == 'lean4'
wasm = re.search(r'LEAN\s+(\d+)/(\d+)', read('wasm-build.log'), re.I)
test = load('replay.log')
assert test['test_report_version'] == 2 and test['entry_errors'] == 0
entry, = test['entries']
assert Path(entry['path']).name == 'replay.lsrk' and entry['status'] == 'complete'
assert len(entry['tests']) == test['passed'] and not entry['fuel_exhausted']
assert all(case['status'] == 'passed' for case in entry['tests'])
assert test['ok'] and not test['failed'] and len(test['arms']) == 3
count = int(read('wasm.log').split()[0])
assert count == test['passed']
mutations = load('mutations.json')
assert mutations and all(m['refused'] for m in mutations)
integrated = suites('integrated.log')
integrated.update(command='bash oracle/adapter/'+('governs.sh' if piece else 'run.sh'),
                  dependent='exact-governs' if piece else 'exact-op', exit_code=int(sys.argv[2]))
if piece:
    integrated.update(stock=suites('stock.log'), control='bash oracle/adapter/governs.sh stock')
    stock = integrated['stock']
    stock['exit_code'] = int(sys.argv[3])
    for key in ("passed", "failed", "failures", "exit_code"):
        actual, expected = integrated[key], integrated["stock"][key]
        if key == "failures":
            actual, expected = sorted(actual), sorted(expected)
        assert actual == expected, integrated
    def outcomes(log):
        return sorted(re.findall(r'^test (.+?) \.\.\. (ok|FAILED|ignored)$', read(log), re.M))
    assert outcomes("stock.log") == outcomes("integrated.log"), "different integration tests or results"
    assert len(outcomes("integrated.log")) >= integrated["passed"] + integrated["failed"]
    assert len(integrated['failures']) == integrated['failed']
    assert bool(integrated['exit_code']) == bool(integrated['failed']), "integration command failure"
    known = {'a_check_that_names_nothing_is_refused', 'every_tracked_path_is_governed', 'every_header_parses'}
    assert set(integrated['failures']) <= known, "unexpected failure in stock and adapter"
    integrated['control_match'] = True
    integrated['check_exit'] = 2 if integrated['failed'] else 0
data = dict(rustc=os.environ['RUSTC_VERSION'], compiler_pin=os.environ['COMPILER_PIN'], exact3_pin=os.environ['EXACT_PIN'],
            host=platform.platform(), command='bash check.sh', rungs={
    '1': dict(commands=['laser build port.lsrk --release --lean --target=native64 --emit-abi abi --static-lib libport.a --json',
                         'laser verify port.lsrk --lean --target={native64,wasm32} --json',
                         'laser build replay.lsrk --lean --release --target=wasm32 --wasm-ld-arg -z --wasm-ld-arg stack-size=2097152 -o port.wasm'],
              targets_verified=2, verified_port=verified, native_port=sites(build['lean_approved'], build['lean_total']),
              wasm_replay=sites(*map(int, wasm.groups()))),
    '2': dict(commands=['(cd oracle && bash rust.sh)', 'bash oracle/harvest.sh', 'python3 oracle/join.py "$s"',
                         'laser test replay.lsrk --target=native64 --json', 'python3 oracle/mutate.py "$s"',
                         'bash oracle/run.sh', 'node oracle/wasm.js port.wasm'],
              reference=suites('reference.log'), vectors=len(read('vectors').splitlines()),
              passed=test['passed'], arms=test['arms'], wasm_passed=count,
              additional_native=read('native.log').splitlines(), refused=len(mutations),
              mutations=[m['name'] for m in mutations]),
    '3': integrated})
mask = int(re.search(r'runtime substituted mask (\d+)', read('native.log'))[1])
data['runtime_substituted'] = [i for i in range(64) if mask & (1 << i)]
# Bind the gate to the current K, tests, vendored snapshot and named fault suite.
manifest = json.loads(Path('oracle/round4/inputs.json').read_text())
data['mutation_inputs_sha256'] = hashlib.sha256(json.dumps(
    {k: manifest[k] for k in ('compiler_pin', 'inputs', 'named')}, sort_keys=True).encode()).hexdigest()
(s/'evidence.json').write_text(json.dumps(data, indent=2)+'\n')
