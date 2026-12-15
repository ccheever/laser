"""wait4 reports the peak of this child, in bytes on Darwin and KiB on Linux."""
import os
import subprocess
import sys
from pathlib import Path

bench = Path(os.environ["OUT_DIR"]) / "bench"
print("pair,first,rust_ns,k_ns,rust_rss_bytes,k_rss_bytes,checksum")
for i in range(5):
    times, rss, digest = {}, {}, set()
    order = ["rust", "k"][::1-2*(i%2)]
    for who in order:
        # Each process writes one short line before exiting.
        with subprocess.Popen([bench, who], stdout=subprocess.PIPE, text=True) as child:
            ns, check = child.stdout.read().split()
            _, status, usage = os.wait4(child.pid, 0)
            child.returncode = os.waitstatus_to_exitcode(status)
            assert child.returncode == 0
        times[who] = ns
        digest.add(check)
        rss[who] = usage.ru_maxrss * (1 if sys.platform == "darwin" else 1024)
    assert len(digest) == 1
    print(i+1, order[0], times["rust"], times["k"], rss["rust"], rss["k"], check, sep=",")
