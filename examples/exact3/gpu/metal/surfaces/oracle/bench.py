import os, resource, shutil, subprocess, sys
from pathlib import Path

work=Path(os.environ["TMPDIR"])
source=(Path(os.environ["RUST_TREE"])/"gpu/metal/src/surface.rs").read_text()
part=source[source.index("fn check_extent("):source.index("    /// Applies the host")]
(work/"extent.rs").write_text("impl Surface {"+part+"}")
shutil.copyfile("oracle/bench.rs",work/"bench.rs")
subprocess.run(["rustc","--edition=2024","-O",work/"bench.rs","-L",work,"-lstatic=candidate","-o",work/"bench"],check=True)
print("sample,arm,ns,accepted,peak_process_bytes")
expected=None
for i in range(8):
    for arm in (["rust","k","control"] if i%2==0 else ["k","rust","control"]):
        with (work/"sample").open("w") as output:
            child=subprocess.Popen([work/"bench",arm],stdout=output)
            _,status,usage=os.wait4(child.pid,0)
            child.returncode=os.waitstatus_to_exitcode(status)
            assert child.returncode==0
        ns,count=(work/"sample").read_text().strip().split(",")
        if expected is None: expected=count
        assert count==expected
        if i: print(i,arm,ns,count,usage.ru_maxrss*(1 if sys.platform=="darwin" else 1024),sep=",")
