"""Compare the layout path in isolation and on both browser fixture sets."""
import csv
import json
from pathlib import Path
import shutil
import statistics
from adapter.integrate import prepare
from check import adapt,measure,BASE
from edge_bench import sample
from geo_bench import report
from workspace import OUT,mirror,run

def build(arm):
    name="geolayout"+arm
    if arm=="shipping":
        work=mirror(name)
        from geo import project
        project(work)
        env={}
    else:
        work,env=prepare(name,"layoutperfabi")
        src=work/"layout/flex/src"
        if arm=="matched":
            measure.adapt(src)
            (src/"resume.rs").write_text("\n".join((BASE/f"adapter/{p}.rs").read_text() for p in ("resume","resume_wire")))
        else:adapt(src)
    env["CARGO_TARGET_DIR"]=str(OUT/("target-"+name))
    crate=work/"layout/flex"
    src=crate/"src"
    with (src/"layout.rs").open("a") as f:
        f.write("\n"+(BASE/"line_bench.rs").read_text()+"\n"+(BASE/"phase_bench.rs").read_text())
    with (src/"lib.rs").open("a") as f:
        f.write("\npub use layout::{bench_lines,bench_phases};\n")
    (crate/"examples/line_driver.rs").write_text("fn main(){exact_layout_flex::bench_lines()}\n")
    (crate/"examples/phase_driver.rs").write_text("fn main(){exact_layout_flex::bench_phases()}\n")
    # Copy the exact browser case body into a timing binary. Leave
    # both the input files and the original test untouched.
    captures=(crate/"tests/support/captures.rs").read_text()
    captures=captures.replace("use super::*;","""use exact_layout::*;
#[path="../tests/support/mod.rs"] mod support;
use support::*;""").replace("#[test]","").replace('../fixtures/', '../tests/fixtures/')
    assert 'fn captured_wrap_and_margin_rectangles()' in captures
    captures+="\nfn main(){for _ in 0..12{captured_wrap_and_margin_rectangles();}}\n"
    (crate/"examples/browser_driver.rs").write_text(captures)
    log=run("cargo","build","--offline","--locked","--release","--jobs","1","-p","exact-layout-flex",
            "--example","line_driver","--example","phase_driver","--example","browser_driver","--message-format=json",
            cwd=work,env=env,log=name+"-build.log")
    files=[json.loads(x) for x in log.stdout.splitlines() if x.startswith("{")]
    exe={r["target"]["name"]:r["executable"] for r in files if r.get("executable")}
    assert set(exe)=={"line_driver","phase_driver","browser_driver"}
    return exe

def drivers():
    stock=build("shipping")
    matched=build("matched")
    linked=build("linked")
    images=(stock,stock,matched,linked)
    records=[]
    for name in ("line_driver","phase_driver","browser_driver"):
        paths=[p[name] for p in images]
        print(name,"bytes",*[Path(p).stat().st_size for p in paths])
        if name!="browser_driver":
            results=[run(p,"check").stdout.strip().split() for p in paths]
            print(name,"checksum, layout and line bytes",results)
            assert len({r[0] for r in results})==1
        for i in range(-4,20):
            v=[None]*4
            for j in range(4):
                a=(i+j)%4
                v[a]=sample(paths[a])
            if i>=0:records.append([name,i,*[r[0] for r in v],*[r[1] for r in v]])
    path=OUT/"layout-drivers.csv"
    with path.open("w") as f:
        w=csv.writer(f,lineterminator="\n")
        w.writerow("workload,pair,rust_ns,control_ns,matched_ns,k_ns,rust_peak,control_peak,matched_peak,k_peak".split(","))
        w.writerows(records)
    rows=list(csv.DictReader(path.read_text().splitlines()))
    report(rows)
    for name in stock:
        r=sorted(int(x["k_ns"])/int(x["matched_ns"]) for x in rows if x["workload"]==name)
        print(name,"K / matched",r[5],statistics.median(r),r[14])

if __name__=="__main__":
    drivers()
