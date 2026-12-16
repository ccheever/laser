"""Measure the stock methods and an uninstrumented K archive in fresh VMs."""
import json
import os
from pathlib import Path
import runpy
import shutil
import subprocess
from groups import combine
from sources import production
import surface_units


def measure(cargo,crate,tmp):
    d=tmp/"surface-measure"
    surface_units.stage(d)
    entry=d/"surface.lsrk"
    from build import scalar_entry
    files=surface_units.NUM+surface_units.sources()
    entry.write_text(combine([scalar_entry(production()),*(p.read_text() for p in files)]))
    build=json.loads(subprocess.check_output([os.environ["LASER"],"build",entry,"--release","--lean",
        "--emit-abi",d,"--static-lib",d/"libsurface.a","--json"]))
    assert build["ok"] and build["verification_mode"]=="lean4"
    installer=runpy.run_path("controllers/oracle/adapter/install.py")
    for f in ("surface_js.rs","wire.rs"):
        shutil.copyfile(crate/"src"/f,d/f)
    installer["install_surface"](d,None)
    installer["install_wire"](d)
    os.environ.update(TUI_ABI=str(d/"surface.rs"),TUI_SURFACE=str(d/"surface_js.rs"),TUI_WIRE=str(d/"wire.rs"))
    shutil.copyfile("controllers/oracle/bench.rs",crate/"examples/surface_measure.rs")
    cargo("rustc","--config","profile.dev.package.exact-tui-stub.opt-level=3",
          "--example","surface_measure","--","-Copt-level=3","-Cdebuginfo=0","-L",d,"-lstatic=surface")
    exe=Path(os.environ["CARGO_TARGET_DIR"])/"debug/examples/surface_measure"
    rows=["workload,sample,arm,elapsed_ns,max_rss_bytes,checksum"]
    for workload in ("resize","wire"):
        expected=None
        for i in range(9):
            arms=["rust","control","k"]
            for arm in arms[i%3:]+arms[:i%3]:
                p=subprocess.Popen([exe,workload,arm],stdout=subprocess.PIPE,text=True)
                _,status,cost=os.wait4(p.pid,0)
                p.returncode=os.waitstatus_to_exitcode(status)
                assert p.returncode==0
                ns,value=map(int,p.stdout.read().split())
                if expected is None: expected=value
                assert value==expected
                rss=cost.ru_maxrss*(1024 if os.uname().sysname=="Linux" else 1)
                rows.append(f"{workload},{i},{arm},{ns},{rss},{value}")
                print(rows[-1],flush=True)
    Path("controllers/bench.csv").write_text("\n".join(rows)+"\n")
