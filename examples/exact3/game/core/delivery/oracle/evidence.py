import hashlib
import json
from pathlib import Path
import platform
import re


def read(name):
    return Path(name).read_text().strip()


def lean(target):
    data = json.loads(read(target + '.json'))
    assert data['ok'] and data['verification_mode'] == 'lean4' and data['lean_certify_ok']
    approved, total = data['lean_approved_sites'], data['lean_total_sites']
    return dict(approved=approved, total=total, residual=total - approved)


def sha(name):
    return hashlib.sha256(Path(name).read_bytes()).hexdigest()


passed, total = re.search(r'3-arm parity test [^:]+: (\d+)/(\d+) passed', read('replay.log')).groups()
assert passed == total and int(total)
receipt = dict(group='delivery', compiler_pin=read('compiler-pin'), exact3_pin=read('exact3-pin'),
               host=dict(system=platform.system(), machine=platform.machine(),
                         release=platform.release(), rust=read('rust-version')),
               join_sha256=sha('gc.lsrk'), base_evidence='../evidence.json',
               rungs={'1': dict(commands=['laser verify gc.lsrk --lean --target={native64,wasm32} --json',
                                           'laser build gc.lsrk --lean --release --target=native64 --emit-abi abi --static-lib libgc.a',
                                           'laser build gc.lsrk --lean --release --target=wasm32 -o gc.wasm'],
                                native64=lean('native64'), wasm32=lean('wasm32')),
                      '2': dict(commands=['./record > vectors.lsrk', 'laser test replay.lsrk --target=native64'],
                                tests=int(total), vectors_sha256=sha('vectors.lsrk'))})
print(json.dumps(receipt, indent=2))
