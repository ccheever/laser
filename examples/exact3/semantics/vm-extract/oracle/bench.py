"""One freshly launched process per arm, one timed loop inside each."""
import csv
import os
import statistics
import subprocess
import sys


def sample(exe):
    with subprocess.Popen([exe, 'bench'], stdout=subprocess.PIPE) as child:
        _, status, usage = os.wait4(child.pid, 0)
        child.returncode = os.waitstatus_to_exitcode(status)
        if child.returncode:
            raise RuntimeError((exe, status))
        nanos = int(child.stdout.read())
    rss = usage.ru_maxrss * (1 if sys.platform == 'darwin' else 1024)
    return nanos, rss


def bench(stock, adapter):
    print('arithmetic32: 4000 runs of 66 instructions per sample')
    sample(stock)
    sample(adapter)
    rows = []
    for i in range(11):
        order = ['rust', 'k'] if i % 2 == 0 else ['k', 'rust']
        result = {arm: sample(stock if arm == 'rust' else adapter) for arm in order}
        rows.append([i, order[0], *result['rust'], *result['k'], *sample(stock)])
    with open('bench.csv', 'w') as dst:
        fields = ['round', 'first', 'rust_ns', 'rust_peak_bytes', 'k_ns', 'k_peak_bytes',
                  'repeat_rust_ns', 'repeat_rust_peak_bytes']
        for f in [sys.stdout, dst]:
            csv.writer(f, lineterminator='\n').writerows([fields] + rows)
    for n in [2, 3, 4, 5]:
        print(fields[n], 'median', statistics.median(r[n] for r in rows))
    for n in [4, 6]:
        ratios = sorted(r[n] / r[2] for r in rows)
        print(fields[n], 'relative to Rust, median and quartiles',
              ratios[5], ratios[2], ratios[8])
