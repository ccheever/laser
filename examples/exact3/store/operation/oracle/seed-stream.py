"""Escalate surviving agent edits on the same native image as the fast stage."""
import ctypes
import os
from pathlib import Path
import sys
sys.dont_write_bytecode = True
from native import Bytes

assert Path(os.environ['KMUTATE_ROOT']).samefile('.')
if not Path('abi/seed.so').is_file():
    # kmutate may launch the full stage alone on its unmodified control.
    import seed

run = ctypes.CDLL('./abi/seed.so').laser_op_frames
run.argtypes = [Bytes, ctypes.POINTER(ctypes.c_bool)]
run.restype = ctypes.c_uint32
paths = sorted((Path(os.environ['S'])/'vectors').iterdir())
assert paths
for path in paths:
    buf = path.read_bytes()
    ok = ctypes.c_bool(False)
    if run(Bytes(buf, len(buf)), ctypes.byref(ok)) or not ok.value:
        raise SystemExit(path.name)
