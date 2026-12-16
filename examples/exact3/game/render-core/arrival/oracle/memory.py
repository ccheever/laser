"""Peak RSS of fresh, single-arm processes for the same digest workload."""
import os
from pathlib import Path
import subprocess
import sys

exe = Path(sys.argv[1])/'bench'
scale = 1 if sys.platform == 'darwin' else 1024
print('sample,rust_peak_bytes,k_peak_bytes,flat_peak_bytes,digest')
for i in range(9):
    peaks=[0,0,0]
    outputs=set()
    for j in range(3):
        arm=(i+j)%3
        with subprocess.Popen([exe,str(arm)],stdout=subprocess.PIPE) as p:
            outputs.add(p.stdout.read().decode().strip())
            _,status,usage=os.wait4(p.pid,0)
            p.returncode=os.waitstatus_to_exitcode(status)
            assert p.returncode==0
        peaks[arm]=usage.ru_maxrss*scale
    assert len(outputs)==1
    print(i,*peaks,outputs.pop(),sep=',')
