"""Run from the copy kmutate creates. No reference or live I/O is needed."""
import ctypes as c
import gzip
import os
from pathlib import Path
import re
import struct
import subprocess
import tempfile


class Slice(c.Structure):
    _fields_ = [("ptr", c.c_char_p), ("len", c.c_uint32)]


def check(lib, code):
    result = c.c_bool()
    for name in re.findall(r"^pub fn (test_fs_\w+)\(", code, re.M):
        assert getattr(lib, "laser_" + name)(c.byref(result)) == 0 and result.value, name
    data = gzip.decompress(Path("oracle/receipts.gz").read_bytes())
    pos = count = 0
    while pos < len(data):
        n = struct.unpack_from("<I", data, pos)[0]
        pos += 4
        row = data[pos:pos+n]
        pos += n
        assert lib.laser_fs_replay(Slice(row, n), c.byref(result)) == 0 and result.value, count
        count += 1
    assert pos == len(data) and count
    print(count, "committed receipts passed")


with tempfile.TemporaryDirectory() as d:
    out = Path(d)
    source = out / "trial.lsrk"
    code = subprocess.check_output(["python3", "oracle/join.py", "oracle/replay.lsrk"], text=True)
    source.write_text(code.replace("\nfn fs_replay(", "\npub fn fs_replay("))
    subprocess.run([os.environ["LASER"], "build", source, "--release", "--emit-abi", out], check=True)
    subprocess.run(["clang", "-shared", "-fPIC", "-ffp-contract=off", out / "trial.c", "-o", out / "test.so"], check=True)
    check(c.CDLL(str(out / "test.so")), code)
