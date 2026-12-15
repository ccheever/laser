"""After check.sh, time identical operations in separate release binaries."""
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys

root=Path.cwd()
work=Path(os.environ["work"]).resolve()
stock=Path(os.environ["RUST_TREE"]).resolve()
adapted=work/"adapter"
digest=hashlib.sha256((work/"cl.lsrk").read_bytes()).hexdigest()
assert digest==json.loads((work/"integration.json").read_text())["digest"]
assert digest in (adapted/"engine/core-layout/src/lib.rs").read_text()
assert (work/"abi/libcl_abi.rlib").read_bytes()==(work/"linked/libcl_abi.rlib").read_bytes()
tree=work/"timing"
for label,source in [("rust",stock),("adapter",adapted)]:
    if not tree.exists():
        shutil.copytree(stock,tree,symlinks=True,ignore=shutil.ignore_patterns(".git","target"))
    crate=Path("engine/core-layout/src")
    src=tree/crate
    for path in (stock/crate).rglob("*.rs"):
        rel=path.relative_to(stock)
        shutil.copyfile(source/rel,tree/rel)
    with (src/"table.rs").open("a") as out:
        probe=Path("oracle/table.rs").read_text().split("pub fn section_order",1)[1]
        out.write("\npub fn section_order"+probe)
    with (src/"inline.rs").open("a") as out:
        probe=Path("oracle/inline.rs").read_text().split("pub fn line_driver",1)[1]
        if label=="adapter":
            probe=probe.replace("inline.lines.get(&id).copied()", "inline.lines.apply(0,false,id,0)")
        out.write("\npub fn line_driver"+probe)
    with (src/"modal.rs").open("a") as out:
        out.write("\npub(crate) fn interior_sample(g:&Geometry)->Option<LayoutInterior>{box_interior(g,LayoutKind::Scroll)}\n")
    with (src/"leaf.rs").open("a") as out:
        out.write('\n#[cfg(not(exact_select_control))]\n#[path="leaf/select.rs"]\nmod bench_select;\n')
        out.write("pub(crate) fn labels(d:&crate::CoreLayoutDriver,id:SlotId)->Rc<str>{d.option_labels(id,LayoutKind::Select).unwrap()}\n")
    with (src/"lib.rs").open("a") as out:
        out.write("\n"+Path("oracle/paired.rs").read_text())
    (src/"bin").mkdir(exist_ok=True)
    (src/"bin/paired.rs").write_text('fn main(){exact_core_layout::driver_bench(&std::env::args().nth(1).unwrap());}\n')
    env=os.environ.copy()
    if label=="adapter":
        env["RUSTC_WORKSPACE_WRAPPER"]=str(root/"oracle/adapter/rustc")
    subprocess.run(["cargo","build","--release","--locked","--offline","-p","exact-core-layout","--bin","paired"],cwd=tree,env=env,check=True)
    shutil.copy2(Path(os.environ["CARGO_TARGET_DIR"])/"release/paired",work/label.replace("adapter","mixed"))

def measure(side,case):
    cmd=[work/side,case]
    if sys.platform=="darwin":
        cmd=[shutil.which("time"),"-l"]+cmd
    p=subprocess.run(cmd, capture_output=True,text=True)
    if p.returncode:
        raise RuntimeError(p.stderr)
    n,ns,checksum=map(int,p.stdout.split())
    rss=re.search(r"(\d+)\s+maximum resident set size",p.stderr)
    return n,ns,checksum,int(rss[1]) if rss else None

out=csv.writer(sys.stdout,lineterminator="\n")
out.writerow(["workload","pair","calls","rust_ns","mixed_ns","control_rust_ns","rust_rss_bytes","mixed_rss_bytes","checksum"])
for case in ["sections","sizes","lines","undo","grid","interior","reserve","select","rollback","insert128","insert2048","insert8192"]:
    for i in range(17):
        results={s: measure(s,case) for s in (["rust","mixed"] if i%2==0 else ["mixed","rust"])}
        a,b,c=results["rust"],results["mixed"],measure("rust",case)
        assert a[::2]==b[::2]==c[::2]
        out.writerow([case,i,a[0],a[1],b[1],c[1],a[3],b[3],a[2]])
        sys.stdout.flush()
