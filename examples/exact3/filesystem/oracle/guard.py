import ctypes as c
import json
import os
import pathlib
import random
import subprocess
import tempfile

scratch = pathlib.Path(os.environ["LANE_ROOT"]) / "scratch"
rust = scratch / "target/release/exact-filesystem"


class Slice(c.Structure):
    _fields_ = [("ptr", c.c_char_p), ("len", c.c_uint32)]


guard = c.CDLL(str(scratch / "guard.so")).laser_fs_guard
rng = random.Random(1030002)
cases = [f"{p}/prod/cohort/{n}" for p in (".exact", ".EXACT")
         for n in ("exact.json", "Exact.json", "EXACT.JSON", ".lock", ".Lock", ".LOCK")]
cases += [".exact/blobs/abc", ".exact/a/b/.lockx", ".exact/x/.lock", "a/b/c/d/.lock"]
for i in range(96):
    s = rng.choice([".exact/a/b/exact.json", ".exact/a/b/.lock", "ordinary/a/b/c"])
    cases.append("".join(ch.upper() if rng.getrandbits(1) else ch for ch in s))
with tempfile.TemporaryDirectory(dir=scratch) as root:
    for s in cases:
        req = dict(op="put", path=s, root=root, bytes="YQ==", token="a" * 48)
        result = json.loads(subprocess.check_output([rust], input=json.dumps(req).encode()))
        actual = c.c_bool()
        assert guard(Slice(s.encode(), len(s)), c.byref(actual)) == 0
        expected = ({"errno": None, "error": "stream heads require putHead; stream locks are never replaced"}
                    if actual.value else {"value": "written"})
        assert expected == result, (s, expected, result)
print(len(cases), "matched put decisions")
