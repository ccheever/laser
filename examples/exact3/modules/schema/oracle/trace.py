"""Measure function entry on a separate copy of the emitted native C.

The uninstrumented library is used for the Rust adapter and suites. This
second replay also checks the result of each call, including buffer retries.
"""
import ctypes as c
import json
import os
from pathlib import Path
import re
import shlex
import subprocess
import sys

class Slice(c.Structure):
    _fields_ = [('ptr', c.c_void_p), ('len', c.c_uint32)]

definitions = {}

def trace(match):
    name, params = match.groups()
    definitions[name] = re.findall(r'Laser(?:Mut)?SliceU(?:8|32)', params)
    return match[0] + f'\n    schema_hits[{len(definitions)-1}]=1;'

pattern = r'(?m)^(?:static )?uint32_t laser_((?:ms_|schema_)\w+)\(([^)]*)\) \{'
source = re.sub(pattern, trace, Path('schema.c').read_text())
expected = set(re.findall(r'(?m)^(?:pub )?fn ((?:ms_|schema_)\w+)\(', Path('schema.lsrk').read_text()))
assert definitions.keys() == expected, definitions.keys() ^ expected
Path('trace.c').write_text(f'unsigned char schema_hits[{len(expected)}];\n'+source)
cc = shlex.split(os.environ.get('CC') or 'clang')
subprocess.run([*cc, '-shared', '-fPIC', '-ffp-contract=off', '-O0', 'trace.c', '-o', 'trace.so', '-lm'], check=True)
lib = c.CDLL(str(Path('trace.so').resolve()))
hits = (c.c_uint8 * len(expected)).in_dll(lib, 'schema_hits')
for i, line in enumerate(Path(sys.argv[1]).read_bytes().splitlines()):
    job, data, ok, answer = json.loads(line)
    name = 'ms_' + job
    fn = getattr(lib, 'laser_' + name)
    params = definitions[name]
    assert params[0] == 'LaserSliceU8' and params[-1] == 'LaserMutSliceU8'
    fn.argtypes = [Slice] * len(params) + [c.POINTER(c.c_int64)]
    fn.restype = c.c_uint32
    size = max(len(data), 128)
    while True:
        assert size <= 0xffffffff
        buffers = [c.create_string_buffer(bytes(data))]
        for kind in params[1:]:
            buffers.append(c.create_string_buffer(size * (4 if kind.endswith('32') else 1)))
        args = [Slice(c.addressof(buf), size if j else len(data)) for j, buf in enumerate(buffers)]
        out = c.c_int64()
        assert fn(*args, c.byref(out)) == 0, (i, job)
        if out.value != -1:
            break
        greater=min(size*2,0xffffffff)
        assert greater>size
        size=greater
    value = bytes.fromhex(answer) if job=='materialize' or (job=='add_sources' and ok and data[9]==7) else answer.encode()
    assert out.value == (-2 if ok is None else len(value) if ok else -3-len(value)), (i, job)
    assert buffers[-1].raw[:len(value)] == value, (i, job)
missing = [name for name, hit in zip(definitions, hits) if not hit]
assert not missing, missing
print(sum(hits))
