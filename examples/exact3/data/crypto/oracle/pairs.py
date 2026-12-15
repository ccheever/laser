"""Run an alternating paired baseline on macOS, checking each checksum."""
import re
import subprocess
import sys

expected = None
for i in range(1):
    row = {}
    for mode in (["k", "rust"] if i % 2 else ["rust", "k"]):
        p = subprocess.run(["/usr/bin/time", "-l", sys.argv[1], mode],
                           check=True, text=True, capture_output=True)
        ns, checksum = p.stdout.split()
        if expected is None:
            expected = checksum
        assert checksum == expected
        rss = re.search(r"(\d+)\s+maximum resident set size", p.stderr)[1]
        row[mode] = [ns, rss]
    print(*row["rust"], *row["k"], checksum, flush=True)
