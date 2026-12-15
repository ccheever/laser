"""Call both exports of the unmodified cdylib example in a fresh process."""
import ctypes as c
import sys
from pathlib import Path

ext='dylib' if sys.platform=='darwin' else 'so'
library=c.CDLL(str(Path(sys.argv[1])/('libreading_wasm.'+ext)))
library.fx_digest.argtypes=[]
library.fx_frame.argtypes=[c.c_uint32]
library.fx_frame.restype=library.fx_digest.restype=c.c_uint64
print(f'{library.fx_digest():016x}')
for n in (1,24,2880,16384):
    print(f'{library.fx_frame(n):016x}')
