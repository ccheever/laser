"""Check the three surviving precondition mutations at the FFI boundary."""
from row_sweep import assemble
from contracts import probe
import os,subprocess
from pathlib import Path
d=Path(os.environ["TMPDIR"])/"handoff-abi"
d.mkdir(exist_ok=True)
body=assemble("handoff",full=True)
p=d/"style.lsrk"
source=Path("handoff.lsrk").read_text().splitlines()
for line in (0,10,21,27):
    lines=body.splitlines(True)
    if line:
        i=next(i for i,s in enumerate(lines) if s.startswith("fn "+source[line-3 if line==10 else line-2].split('fn ')[1]))
        i+=2 if line==10 else 1
        assert lines[i].rstrip()==source[line-1]
        lines[i]=lines[i].replace(" and "," or ")
    p.write_text("".join(lines))
    subprocess.run([os.environ["LASER"],"build",p,"--release","--emit-abi",d,"--static-lib",d/"libstyle.a","--json"],check=True,stdout=subprocess.DEVNULL)
    subprocess.run(["rustc","-O","--edition=2021","--crate-name","laser_style","--crate-type=rlib",d/"style.rs","-Lnative="+str(d),"-lstatic=style","--out-dir",d],check=True)
    try:
        probe(d,d)
    except subprocess.CalledProcessError as e:
        assert line and e.cmd==[d/"contracts"] and e.returncode==101,e
        print("handoff",line,"and or ABI rejected",flush=True)
    else:
        print("handoff",line,"control passed" if not line else "and or nested contract still rejects",flush=True)
