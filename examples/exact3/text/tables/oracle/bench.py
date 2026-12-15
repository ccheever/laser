"""One fresh process per sample. Darwin wait4 reports peak RSS in bytes."""
import os
from pathlib import Path
import statistics as stats
import subprocess
import sys

rss_unit = 1 if sys.platform == "darwin" else 1024
digests = set()


def measure(arm):
    exe = "./timing-k" if arm == "K" else "./timing-rust"
    with subprocess.Popen([exe], stdout=subprocess.PIPE, text=True) as child:
        _, status, usage = os.wait4(child.pid, 0)
        child.returncode = os.waitstatus_to_exitcode(status)
        assert child.returncode == 0
        digest, ns = child.stdout.read().split()
        digests.add(digest)
        assert len(digests) == 1
        return int(ns), usage.ru_maxrss * rss_unit


print("order,R_ns,K_ns,control_ns,R_RSS_B,K_RSS_B,control_RSS_B")
rows = []
for i in range(3):
    order = "RKC" if i % 2 == 0 else "CKR"
    samples = {arm: measure(arm) for arm in order}
    times, peaks = zip(*(samples[arm] for arm in "RKC"))
    print(order, *times, *peaks, sep=",", flush=True)
    rows.append(times + peaks)

print("checksum", digests.pop())
print("medians", *map(stats.median, zip(*rows)))
for i in (1, 2):
    changes = sorted(100 * (r[i] / r[0] - 1) for r in rows)
    print("KC"[i-1], "median % and quartiles", stats.median(changes), stats.quantiles(changes))
for arm in ("rust", "k"):
    print(arm, "executable bytes", Path("timing-" + arm).stat().st_size)
