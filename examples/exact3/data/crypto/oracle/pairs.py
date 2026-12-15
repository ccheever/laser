"""Run one paired sample of the named workload: Rust then K, checksums equal.

Prints `rust_ns rust_peak_rss k_ns k_peak_rss checksum`. The peak is the
largest child so far, in the unit `getrusage` uses on the host.
"""
import resource
import subprocess
import sys

expected = None
row = {}
for mode in ("rust", "k"):
    p = subprocess.run([sys.argv[1], mode], check=True, text=True, capture_output=True)
    ns, checksum = p.stdout.split()
    if expected is None:
        expected = checksum
    assert checksum == expected
    row[mode] = [ns, resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss]
print(*row["rust"], *row["k"], checksum, flush=True)
