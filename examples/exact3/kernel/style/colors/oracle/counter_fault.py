import os
from pathlib import Path
from row_sweep import assemble
import check as c,counters
c.work=Path(os.environ["TMPDIR"])/"counter-fault"
c.abi=c.work/"abi"
c.abi.mkdir(parents=True,exist_ok=True)
p=c.work/"style.lsrk"
source=assemble("table")
for fault in (False,True):
    p.write_text(source.replace('if checked: return value+1','if false: return value+1') if fault else source)
    c.run(c.laser,"build",p,"--release","--emit-abi",c.abi,"--static-lib",c.abi/"libstyle.a","--json")
    c.run("rustc","-O","--edition=2021","--crate-name","laser_style","--crate-type","rlib",c.abi/"style.rs","-Lnative="+str(c.abi),"-lstatic=style","--out-dir",c.abi)
    try:
        print(counters.matrix(c))
        assert not fault
    except RuntimeError as exc:
        assert fault and "assertion" in str(exc),exc
        print("checked -> false rejected",str(exc)[-230:])
