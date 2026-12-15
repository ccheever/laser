"""Rebuild one changed implementation at a time and replay the Rust outputs."""
import ctypes as c
import json
import os
from pathlib import Path
import subprocess

class Slice(c.Structure):
    _fields_ = [('ptr', c.c_void_p), ('length', c.c_uint32)]

p = 'sv'
cases = list(zip(Path('cases.jsonl').read_bytes().splitlines(),
                 map(json.loads, Path('answers.jsonl').read_text().splitlines()), strict=True))
base = Path(p + '.lsrk').read_text()
store = c.create_string_buffer(4 * 262144)
tmp = c.create_string_buffer(65536)
dst = c.create_string_buffer(65536)
for i, (name, old, new) in enumerate(json.load(open('seeds.json'))):
    assert old in base, name
    Path('changed.lsrk').write_text(base.replace(old, new, 1))
    with open('mutation.log', 'w') as log:
        subprocess.run([os.environ['LASER'], 'build', 'changed.lsrk', '--release', '--lean',
                        '--target=native64', '--emit-abi', '.'], check=True, stdout=log)
    lib = f'./changed{i}.so'
    subprocess.run(['clang','-O3','-ffp-contract=off','-shared','-fPIC','changed.c','-o',lib],check=True)
    run = getattr(c.CDLL(lib), 'laser_'+p+'_run')
    for idx, (line, expected) in enumerate(cases):
        src = c.create_string_buffer(line)
        n = c.c_uint64()
        status = run(Slice(c.addressof(src),len(line)),Slice(c.addressof(store),262144),
                     Slice(c.addressof(tmp),65536),Slice(c.addressof(dst),65536),c.byref(n))
        got = dst.raw[:n.value-1] if n.value else None
        if status or got != (None if expected is None else expected.encode()):
            print(name, 'refused at', idx, 'status', status, flush=True)
            break
    else:
        raise AssertionError('survived: '+name)
