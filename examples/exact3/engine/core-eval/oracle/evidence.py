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
approved, sites = map(int, re.search(r'(\d+)/(\d+) CheckIr sites approved', read('build.log')).groups())
redirect, rd_sites = map(int, re.search(r'(\d+)/(\d+) CheckIr sites approved', read('redirect.log')).groups())
assert 'laser_test_ce_redirect' in read('redirect-tests.log')
assert 'PROVED' in read('verify.log')
vectors = json.loads(read('replayed.json'))
faults = [line for line in read('fault.log').splitlines() if line.startswith('refused ')]
assert faults and 'miss ' not in read('fault.log')
integrated = passed('adapter.log')
live = int(read('compare.log').split()[0])
assert live == sum(vectors.values())
assert integrated[:5] == [10, 12, 6, 2, 5] and integrated[5] >= 11
assert sum(passed('rust-tests.log')) == 13 + integrated[5]
report = dict(
    compiler_pin=pin, rustc=read("rust-version").strip(), rust_pin='fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f',
    host=platform.platform(), rungs={
        '1': dict(commands=[
            'laser verify ce.lsrk --target=native64 --lean',
            'laser build ce.lsrk --target=native64 --release --lean --emit-abi out --static-lib out/libce.a',
            'laser build ce.lsrk --target=wasm32 --release --lean --wasm-ld-arg -z --wasm-ld-arg stack-size=1048576 -o ce.wasm',
            'node oracle/wasm.js ce.wasm', 'source oracle/redirect.sh'],
            approved=approved, residual=sites-approved,
            redirect=dict(approved=redirect, residual=rd_sites-redirect, wasm=read('redirect-wasm.log').splitlines()[0], tests=len(read('redirect-tests.log').splitlines())),
            wasm=read('wasm.log').splitlines()[0],
            wasm_tests=len(read('wasm-tests.log').splitlines())),
        '2': dict(commands=[
            'laser test redirect.lsrk --target=native64', 'source oracle/collect.sh', 'python3 oracle/corpus.py', 'cargo test --offline --locked --tests',
            'source oracle/run.sh', 'laser test ce.lsrk --target=native64',
            'python3 oracle/replay.py text number quadratic rem lists record bounds wire calls routes traps link "fmt-*"',
            'laser test replay.lsrk --target=native64', 'python3 -u oracle/mutate.py'],
            rust_tests=sum(passed('rust-tests.log')), direct=read('direct.log').splitlines(),
            vectors=vectors, total_vectors=sum(vectors.values()),
            three_arm_redirect=parity('redirect-parity.log'), three_arm_core=parity('core.log'), three_arm_tests=parity('replay.log'),
            mutations=len(faults), refused=faults),
        '3': dict(commands=['source oracle/adapter/run.sh',
                            'cargo test --workspace --offline --locked -- --test-threads=1'],
                  runtime_vectors=live, linked_literals=int(read('adapter/literal_count')),
                  tests=dict(zip(['core-data','inline','format_locales','record','untrusted','abi'],integrated)))})
(scratch / 'evidence.json').write_text(json.dumps(report, indent=2)+'\n')
