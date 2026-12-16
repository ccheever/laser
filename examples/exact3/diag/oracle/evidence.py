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
                failures=re.findall(r'^test (.*?) \.\.\. FAILED$', log, re.M))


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
port_wasm = re.search(r'LEAN\s+(\d+)/(\d+)', read('wasm-port.log'), re.I)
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
data = dict(rustc=os.environ['RUSTC_VERSION'], compiler_pin=os.environ['COMPILER_PIN'], exact3_pin=os.environ['EXACT_PIN'],
            host=platform.platform(), command='bash check.sh', rungs={
    '1': dict(commands=['laser build port.lsrk --release --lean --target=native64 --emit-abi abi --static-lib libport.a --json',
                         'laser verify port.lsrk --lean --target={native64,wasm32} --json',
                         'laser build port.lsrk --lean --release --target=wasm32 -o port.wasm',
                         'laser build wasm_replay.lsrk --lean --release --target=wasm32 -o replay.wasm'],
              targets_verified=2, verified_port=verified, native_port=sites(build['lean_approved'], build['lean_total']),
              wasm_port=sites(*map(int, port_wasm.groups())), wasm_replay=sites(*map(int, wasm.groups()))),
    '2': dict(commands=['(cd oracle && bash rust.sh)', 'bash oracle/harvest.sh', 'python3 oracle/join.py "$s"',
                         'laser test replay.lsrk --target=native64 --json', 'python3 oracle/mutate.py "$s"',
                         'bash oracle/run.sh', 'node oracle/wasm.js replay.wasm'],
              reference=suites('reference.log'), vectors=len(read('vectors').splitlines()),
              passed=test['passed'], arms=test['arms'], wasm_passed=count,
              additional_native=read('native.log').splitlines(), refused=len(mutations),
              mutations=[m['name'] for m in mutations]),
    '3': integrated})
controls = load('build-controls.json')
assert controls['stock_overwrite_refused']
mask = int(read('adapter.runtime'))
controls['runtime_substituted'] = [i for i in range(64) if mask & (1 << i)]
data['controls'] = controls
shared = load('shared-tests.json')
lists = int(read('shared-compare.log').split()[0])
assert lists >= 1000000 and 'web diagnostic lists matched' in read('shared-compare.log')
data['shared'] = dict(commands=['bash oracle/shared/check.sh', 'bash oracle/shared/compare.sh'],
                      tests=shared['passed'], lists=lists, targets_verified=2)
finding_tests = load('findings-tests.json')
assert finding_tests['ok'] and len(finding_tests['arms']) == 3
assert int(read('findings-wasm.log').split()[0]) == finding_tests['passed']
assert read('findings-compare.log').strip() == '1000000 finding payloads matched'
finding_sites = {}
for target in ['native64', 'wasm32']:
    v = load('findings-'+target+'.json')
    assert v['ok'] and v['certify_ok'] and v['verification_mode'] == 'lean4'
    finding_sites[target] = sites(v['lean_approved_sites'], v['lean_total_sites'])
finding_build = load('findings/build.json')
assert finding_build['ok'] and finding_build['verification_mode'] == 'lean4'
sample = Path('oracle/findings/inputs.json').read_bytes()
data['findings'] = dict(commands=['bash oracle/findings/check.sh', 'bash oracle/findings/compare.sh'],
                        tests=finding_tests['passed'], wasm_passed=finding_tests['passed'],
                        payloads=1000000, verified=finding_sites,
                        native=sites(finding_build['lean_approved'], finding_build['lean_total']),
                        refused=json.loads(sample)['refused'],
                        mutation_manifest_sha256=hashlib.sha256(sample).hexdigest())
# Bind the gate to the current K, tests, vendored snapshot and named fault suite.
manifest = json.loads(Path('oracle/round4/inputs.json').read_text())
data['mutation_inputs_sha256'] = hashlib.sha256(json.dumps(
    {k: manifest[k] for k in ('compiler_pin', 'inputs', 'named')}, sort_keys=True).encode()).hexdigest()
(s/'evidence.json').write_text(json.dumps(data, indent=2)+'\n')
