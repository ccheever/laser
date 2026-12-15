"""One paired sample. The driver times the loop and wait4 reports process RSS."""
import os
from pathlib import Path
import sys

exe = Path(os.environ["TMPDIR"]) / "release/compare"


def sample(mode):
    rd, wr = os.pipe()
    pid = os.fork()
    if pid == 0:
        os.close(rd)
        os.dup2(wr, 1)
        os.execv(exe, [str(exe), mode])
    os.close(wr)
    with os.fdopen(rd) as stream:
        result = stream.read()
    _, status, usage = os.wait4(pid, 0)
    assert status == 0
    ns, checksum = map(int, result.split())
    return ns, usage.ru_maxrss * (1 if sys.platform == "darwin" else 1024), checksum


print("mixed 4096 sweeps x 16 band and edge pairs")
print("mode ns peak_rss_bytes checksum")
rust = sample("rust")
k = sample("k")
assert rust[-1] == k[-1]
print("rust", *rust)
print("k", *k)
