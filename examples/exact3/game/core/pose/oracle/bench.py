"""One warmed process per sample. Alternate call order. GNU time reports peak KiB."""
from pathlib import Path
import subprocess
def run(arm):
    elapsed=subprocess.check_output(['/usr/bin/time','-f','%M','-o','peak','./bench',arm],text=True)
    return int(elapsed),int(Path('peak').read_text())
print('root_admission_505000,first,rust_ns,laser_ns,rust_peak_kib,laser_peak_kib')
for i in range(11):
    order=['rust','laser'][::1 if i%2==0 else -1]
    result={name:run(name) for name in order}
    rt,rm=result['rust']
    kt,km=result['laser']
    print(i,order[0],rt,kt,rm,km,sep=',',flush=True)
