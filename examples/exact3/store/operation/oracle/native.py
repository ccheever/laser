"""A full native stream check for focused survivors and the audit controls."""
import ctypes
import os
from pathlib import Path
import subprocess

s = Path(os.environ['S'])


class Bytes(ctypes.Structure):
    _fields_ = [('ptr', ctypes.c_char_p), ('len', ctypes.c_uint32)]


def replay(name, source):
    # Expose only a test helper in the disposable native module.
    src = s/f'stream_{name}.lsrk'
    src.write_text(source.replace('fn op_frames(', 'pub fn op_frames('))
    abi = s/f'stream_{name}'
    subprocess.run([os.environ['LASER'], 'build', str(src), '--lean', '--release',
                    '--target=native64', '--emit-abi', str(abi)], check=True,
                   stdout=subprocess.DEVNULL)
    library = abi/'stream.so'
    subprocess.run(['clang', '-std=c11', '-fPIC', '-shared', '-ffp-contract=off',
                    '-O3', str(abi/(src.stem + '.c')), '-o', str(library)], check=True)
    run = ctypes.CDLL(str(library)).laser_op_frames
    run.argtypes = [Bytes, ctypes.POINTER(ctypes.c_bool)]
    run.restype = ctypes.c_uint32
    failed = []
    for path in sorted((s/'vectors').iterdir()):
        buf = path.read_bytes()
        ok = ctypes.c_bool(False)
        status = run(Bytes(buf, len(buf)), ctypes.byref(ok))
        if status or not ok.value:
            failed.append(path.name)
    return failed
