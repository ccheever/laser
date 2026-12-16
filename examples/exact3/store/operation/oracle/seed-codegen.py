"""Two kmutate stages for the source emitter, using frozen build outputs."""
import ctypes
import os
from pathlib import Path
import re
import subprocess
import sys

assert Path(os.environ['KMUTATE_ROOT']).samefile('.')
laser = os.environ['LASER']
files = ['sha256.lsrk', 'schema.lsrk']
if os.environ['OP_FILE'] == 'emit.lsrk' or '--full' in sys.argv:
    files += ['emit.lsrk', 'oracle/codegen-vectors.lsrk']
if os.environ['OP_FILE'] == 'schema.lsrk':
    files += ['oracle/schema-vectors.lsrk', 'oracle/schema-guards.lsrk']
source = ''.join(Path(f).read_text() for f in files)
Path('emit_test.lsrk').write_text(source)
if sys.argv[1:] == ['--full']:
    subprocess.run([laser, 'test', 'emit_test.lsrk', '--json'], check=True)
else:
    subprocess.run([laser, 'build', 'emit_test.lsrk', '--lean', '--release',
                    '--target=native64', '--emit-abi', 'abi'], check=True)
    subprocess.run(['clang', '-std=c11', '-O0', '-fPIC', '-shared', '-ffp-contract=off',
                    'abi/emit_test.c', '-o', 'abi/emit_test.so'], check=True)
    lib = ctypes.CDLL('./abi/emit_test.so')
    tests = re.findall(r'^pub fn (test_op_\w+)\(\)', source, re.M)
    assert tests
    for name in tests:
        ok = ctypes.c_bool(False)
        if getattr(lib, 'laser_'+name)(ctypes.byref(ok)) or not ok.value:
            raise SystemExit(name)
