"""Alternate processes and collect peak RSS for the measured binary."""
import re
import subprocess
import sys


def run(arm):
    # A Python fork's high water mark can exceed that of the benchmark.
    # Let the platform's time executable launch and measure it directly.
    mac = sys.platform == "darwin"
    flags = ["-l"] if mac else ["-f", "%M"]
    result = subprocess.run(["time", *flags, "./bench", arm], capture_output=True,
                            text=True, check=True)
    if mac:
        size = re.search(r"(\d+)\s+maximum resident set size", result.stderr)
        if not size:
            raise RuntimeError(result.stderr)
        peak = int(size[1]) // 1024
    else:
        peak = int(result.stderr.strip())
    return int(result.stdout), peak


print('root_admission_505000,first,rust_ns,laser_ns,rust_peak_kib,laser_peak_kib')
for i in range(11):
    order = ['rust', 'laser'][::1 if i % 2 == 0 else -1]
    result = {name: run(name) for name in order}
    rt, rm = result['rust']
    kt, km = result['laser']
    print(i, order[0], rt, kt, rm, km, sep=',', flush=True)
