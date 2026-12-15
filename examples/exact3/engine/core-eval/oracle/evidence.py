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
    return list(map(int, re.findall(r'test result: ok. (\d+) passed', read(name))))

pin = read('compiler-pin').strip()
assert re.fullmatch(r'[0-9a-f]{40}', pin)
def proofs(module, native, wasm, minimum, residual, emitted):
    accepted, sites, checks = map(int, re.search(
        r'(\d+)/(\d+) CheckIr sites approved by Lean, (\d+) residual', read(native)).groups())
    wasm_pair = tuple(map(int, re.search(r'LEAN (\d+)/(\d+)\)', read(wasm)).groups()))
    assert wasm_pair == (accepted, sites), (module, wasm_pair, accepted, sites)
    assert accepted >= minimum and sites - accepted == checks == residual, (module, accepted, checks)
    for log in (native, wasm):
        assert int(re.search(r'emitted=(\d+)', read(log))[1]) == emitted, log
    return accepted, sites

approved, sites = proofs('core', 'build.log', 'wasm.log', 3077, 1557, 1462)
redirect, rd_sites = proofs('redirect', 'redirect.log', 'redirect-wasm.log', 2227, 341, 341)
assert 'laser_test_ce_redirect' in read('redirect-tests.log')
assert re.match(r'^verify .*: PROVED ', read('verify.log'))
guards = read('guards.log').splitlines()
assert [line.split()[0] for line in guards] == [f'M{i}' for i in range(1,13)]
assert all(re.search(r' (test_\w+|group \d+ row \d+)$', line) for line in guards)
skip = read('skipped.log').splitlines()
assert int(skip[0].split()[0]) > 0 and skip[1] == 'refused skip-K facade'
sweeps = {k:int(v) for k,v in re.findall(r'^(angles|unicode|wire|parseNumber|native_props) (\d+) ', read('direct.log'), re.M)}
assert len(sweeps)==5 and min(sweeps.values())>=1000000 and sweeps['unicode']==1112064
vectors = json.loads(read('replayed.json'))
faults = [line for line in read('fault.log').splitlines() if line.startswith('refused ')]
assert len(faults)==39 and 'miss ' not in read('fault.log')
integrated = passed('adapter.log')
live = int(read('compare.log').split()[0])
assert live == sum(vectors.values())
reference = [n for n in passed('rust-tests.log') if n]
assert len(reference) == 4 and integrated[2:6] == reference and all(integrated[:2])
for test in re.findall(r'^fn (audit_\w+)\(\) \{', Path('oracle/adapter/abi.rs').read_text(), re.M):
    for log in ('rust-tests.log', 'adapter.log'):
        assert f'test {test} ... ok' in read(log), (test, log)
assert parity('core.log') == len(read('wasm-tests.log').splitlines())
assert parity('redirect-parity.log') == len(read('redirect-tests.log').splitlines())
report = dict(
    compiler_pin=pin, rustc=read("rust-version").strip(), rust_pin='fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f',
    host=platform.platform(), rungs={
        '1': dict(base=read('base.log').splitlines(), commands=['python3 oracle/base.py',
            'laser verify ce.lsrk --target=native64 --lean',
            'laser build ce.lsrk --target=native64 --release --lean --emit-abi out --static-lib out/libce.a',
            'laser build ce.lsrk --target=wasm32 --release --lean --wasm-ld-arg -zstack-size=1048576 -o ce.wasm',
            'node oracle/wasm.js ce.wasm', 'source oracle/redirect.sh'],
            approved=approved, residual=sites-approved,
            redirect=dict(approved=redirect, residual=rd_sites-redirect, wasm=read('redirect-wasm.log').splitlines()[0], tests=len(read('redirect-tests.log').splitlines())),
            wasm=read('wasm.log').splitlines()[0],
            wasm_tests=len(read('wasm-tests.log').splitlines())),
        '2': dict(commands=[
            'laser test redirect.lsrk --target=native64', 'rustc --edition=2021 -O oracle/debug_table.rs and compare generated ranges', 'source oracle/collect.sh', 'python3 oracle/corpus.py', 'cargo test --offline --locked --tests',
            'source oracle/run.sh', 'laser test ce.lsrk --target=native64',
            'python3 oracle/replay.py text number quadratic rem lists record bounds wire calls routes traps link "fmt-*"',
            'laser test replay.lsrk --target=native64', 'python3 -u oracle/mutate.py', 'python3 oracle/guards.py'],
            rust_tests=sum(passed('rust-tests.log')), direct=read('direct.log').splitlines(),
            vectors=vectors, total_vectors=sum(vectors.values()),
            three_arm_redirect=parity('redirect-parity.log'), three_arm_core=parity('core.log'), three_arm_tests=parity('replay.log'),
            mutations=len(faults), refused=faults, audit_guards=guards, generated=sweeps),
        '3': dict(negative_control=skip, commands=['source oracle/adapter/control.sh', 'source oracle/adapter/run.sh',
                            'cargo test --workspace --offline --locked -- --test-threads=1'],
                  runtime_vectors=live, linked_literals=int(read('adapter/literal_count')),
                  tests=dict(zip(['core-data','inline','format_locales','record','untrusted','abi'],integrated)))})
(scratch / 'evidence.json').write_text(json.dumps(report, indent=2)+'\n')
