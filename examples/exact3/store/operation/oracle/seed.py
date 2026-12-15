"""Run inside kmutate's private copy. Build only its K, then test frozen answers."""
import ctypes
import os
from pathlib import Path
import re
import subprocess

root = Path(os.environ['KMUTATE_ROOT'])
assert root.samefile('.')
schema = os.environ['OP_FILE'] == 'schema.lsrk'
if schema:
    files = ['sha256.lsrk', 'schema.lsrk', 'oracle/schema-vectors.lsrk', 'oracle/schema-guards.lsrk']
else:
    files = ['constants.lsrk', 'vendor/base/text.lsrk', 'vendor/base/codec.lsrk',
             'receipt.lsrk', 'sha256.lsrk', 'wire.lsrk', 'form.lsrk', 'snapshot.lsrk',
             'evaluate.lsrk', 'agent.lsrk', *sorted(Path('tests').glob('*.lsrk')),
             'bridge.lsrk', 'oracle/requests.lsrk', 'oracle/boundaries.lsrk', 'oracle/vectors.lsrk']
source = '\n'.join(Path(f).read_text().replace('@export_abi\n', '') if str(f).startswith('vendor/')
                   else Path(f).read_text() for f in files)
Path('seed.lsrk').write_text(source)
subprocess.run([os.environ['LASER'], 'build', 'seed.lsrk', '--lean', '--release',
                '--target=native64', '--emit-abi', 'abi'], check=True)
subprocess.run(['clang', '-std=c11', '-O0', '-fPIC', '-shared', '-ffp-contract=off',
                'abi/seed.c', '-o', 'abi/seed.so'], check=True)
lib = ctypes.CDLL('./abi/seed.so')
tests = re.findall(r'^pub fn (test_op_\w+)\(\)', source, re.M)
assert tests
for name in tests:
    ok = ctypes.c_bool(False)
    status = getattr(lib, 'laser_' + name)(ctypes.byref(ok))
    if status or not ok.value:
        raise SystemExit(name)

# Generated constants also have a byte-for-byte contract. Reuse the
# independent schema fixture validated by table.py, including unused tags.
if os.environ['OP_FILE'] == 'constants.lsrk':
    fixture = Path('oracle/schema-vectors.lsrk').read_text()
    encoded = re.search(r'op_same_bytes\(a: dst.as_slice\(\), b: b"([^"]+)"', fixture)[1]
    assert Path('constants.lsrk').read_bytes() == bytes.fromhex(encoded.replace('\\x', ''))
