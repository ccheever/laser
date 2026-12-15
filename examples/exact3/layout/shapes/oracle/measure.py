"""Paired process measurements on macOS. Times are internal to the driver."""
import os
from pathlib import Path
import re
import subprocess

scratch = Path(os.environ["LANE_ROOT"]) / "scratch"
exe = scratch / "release/compare"
checksum = None


def sample(mode):
    global checksum
    run = subprocess.run(["/usr/bin/time", "-l", exe, mode], capture_output=True,
                         text=True, check=True)
    ns, actual = map(int, run.stdout.split())
    if checksum is None:
        checksum = actual
    assert checksum == actual
    fields = ["maximum resident set size", "instructions retired", "peak memory footprint"]
    counters = [int(re.search(r"(\d+)\s+" + field, run.stderr).group(1)) for field in fields]
    return [ns, *counters]


print("mixed 4096 sweeps x 16 band and edge pairs")
print("mode ns peak_rss_bytes retired_instructions footprint_bytes checksum")
for mode in ("rust", "k"):
    print(mode, *sample(mode), checksum)
