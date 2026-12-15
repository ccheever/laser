import csv
import subprocess
import shlex
from pathlib import Path

def bench(out,bindings,run,rust,flags):
    run("rustc",*flags,*shlex.split(bindings),Path("oracle/bench.rs").resolve(),"-o",out/"bench",cwd=rust)
    rows=[]
    for i in range(8):
        for arm in (["k","rust"] if i%2 else ["rust","k"]):
            result=subprocess.run(["/usr/bin/time","-f","%M",out/"bench",arm],text=True,capture_output=True,check=True)
            ns,checksum=map(int,result.stdout.split())
            rows.append([i,arm,ns,int(result.stderr.strip()),checksum])
            print(*rows[-1])
    assert len({r[-1] for r in rows})==1
    with open("oracle/samples.csv","w") as f:
        writer=csv.writer(f,lineterminator="\n")
        writer.writerow(["pair","runner","elapsed_ns","peak_kib","checksum"])
        writer.writerows(rows)
