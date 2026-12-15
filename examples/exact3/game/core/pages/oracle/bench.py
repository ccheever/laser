import re
import subprocess
import sys


def sample(arm):
    if sys.platform == "darwin":
        run = subprocess.run(["/usr/bin/time", "-l", "./bench", arm],
                             capture_output=True, text=True, check=True)
        first, repeat = map(int, run.stdout.split())
        rss = int(re.search(r"(\d+)\s+maximum resident set size", run.stderr)[1])
        return first, repeat, rss // 1024
    return map(int, subprocess.check_output(["./bench", arm]).split())


print("pair,rust_ns,k_ns,rust_peak_kib,k_peak_kib,rust_repeat_ns,k_repeat_ns")
for i in range(7):
    results = {}
    for arm in (['rust','k'] if i%2==0 else ['k','rust']):
        first, repeat, peak = sample(arm)
        results[arm] = first, peak, repeat
    print(i, *(results[arm][j] for j in range(3) for arm in ['rust','k']),sep=',')
