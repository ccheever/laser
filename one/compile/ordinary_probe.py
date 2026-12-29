"""One isolated native probe; parent captures stdout and all diagnostics privately."""
import ctypes
import json
import resource
import sys
from ordinary_edits import VALUES


def main():
    resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
    lib = ctypes.CDLL(sys.argv[1])
    f = lib.s_num_text
    f.argtypes, f.restype = [ctypes.c_double, ctypes.c_void_p], ctypes.c_uint32
    print('native-ready', flush=True)
    for index, x in enumerate(VALUES):
        buf = (ctypes.c_ubyte * 64)()
        n = f(x, buf)
        if n > 64:
            return 4
        print(json.dumps([index, bytes(buf[:n]).hex()]), flush=True)
    return 0


if __name__ == '__main__':
    sys.exit(main())
