"""Match raw assembly samples with a separate peak-RSS process for each arm."""
import os
from pathlib import Path
import subprocess
import sys

cmd = [sys.executable,'oracle/keys_group.py','bench']
output = subprocess.check_output(cmd, text=True)
print(output,end='')
work = Path(output.splitlines()[0].split('Logs in ')[1])
samples = (work/'log5').read_text()
assert samples.startswith('pair,first,')
Path('oracle/paired.csv').write_text(samples)
measurements = ['arm,peak_rss_bytes,checksum']
for i,name in enumerate(['shipping','k','flat']):
    child = subprocess.Popen([work/'bench',str(i)], stdout=subprocess.PIPE,text=True)
    _,status,usage = os.wait4(child.pid,0)
    child.returncode = os.waitstatus_to_exitcode(status)
    assert child.returncode == 0
    check = int(child.stdout.read())
    assert check == int(samples.splitlines()[1].split(',')[-1])
    peak = usage.ru_maxrss * (1 if sys.platform == 'darwin' else 1024)
    measurements.append(f'{name},{peak},{check}')
summary = '\n'.join(measurements)+'\n'
Path('oracle/memory.csv').write_text(summary)
print(summary,end='')
