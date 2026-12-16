"""Exercise the same vectors through the lead's aggregate, including its providers."""
import ctypes as c
import json
import os
from pathlib import Path
import subprocess
import sys

target = Path(os.environ["CARGO_TARGET_DIR"]).resolve() / "vulkan_join"
subprocess.run([sys.executable, "oracle/combined.py", "joined"], cwd="..", check=True)
lib = Path(os.environ["S"]) / "libjoined.so"
if sys.platform == "darwin":
    link = ["-dynamiclib", "-Wl,-all_load", target/"libvulkan.a"]
else:
    link = ["-shared", "-Wl,--whole-archive", target/"libvulkan.a", "-Wl,--no-whole-archive"]
subprocess.run(["cc", "-ffp-contract=off", *link, "-lm", "-o", lib], check=True)

class Loan(c.Structure):
    _fields_ = [("ptr", c.POINTER(c.c_uint64)), ("len", c.c_uint32)]

library = c.CDLL(str(lib))
rows = Path("oracle/expanded").read_text().splitlines()
for line, row in enumerate(rows, 1):
    name, before, after, code = json.loads(row)
    fn = getattr(library, "laser_" + name)
    fn.argtypes = [Loan, c.POINTER(c.c_uint32)]
    fn.restype = c.c_uint32
    words = (c.c_uint64 * len(before))(*before)
    result = c.c_uint32()
    status = fn(Loan(words, len(before)), c.byref(result))
    assert status == 0 and result.value == code and list(words) == after, (line, name)
print("joined native", len(rows), flush=True)
subprocess.run(["node", "oracle/joined.cjs", target/"vulkan.wasm", "oracle/expanded"], check=True)
