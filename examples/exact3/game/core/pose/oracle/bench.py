"""Alternate processes and collect each child's own peak RSS with wait4."""
import os
import subprocess
import sys


def run(arm):
    with subprocess.Popen(["./bench", arm], stdout=subprocess.PIPE) as child:
        elapsed = child.stdout.read()
        _, status, usage = os.wait4(child.pid, 0)
        child.returncode = os.waitstatus_to_exitcode(status)
        if child.returncode:
            raise SystemExit(f"{arm} failed ({child.returncode})")
    kib = usage.ru_maxrss
    if sys.platform == "darwin":
        kib //= 1024
    return int(elapsed), kib


print('root_admission_505000,first,rust_ns,laser_ns,rust_peak_kib,laser_peak_kib')
for i in range(11):
    order = ['rust', 'laser'][::1 if i % 2 == 0 else -1]
    result = {name: run(name) for name in order}
    rt, rm = result['rust']
    kt, km = result['laser']
    print(i, order[0], rt, kt, rm, km, sep=',', flush=True)
