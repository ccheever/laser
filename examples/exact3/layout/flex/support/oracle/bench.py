"""Whole-program time and peak RSS with a second copy of the shipping arm."""
import csv,json,statistics
from pathlib import Path
from adapter.integrate import prepare
from check import BASE,install,library
from edge_bench import sample
from geo_bench import report
from workspace import OUT,mirror,run

def build(arm):
    name="geosupport"+arm
    if arm=="shipping":
        work=mirror(name)
        from geo import project
        project(work)
        env={}
    else:
        work,env=prepare(name,"supportperfabi")
        if arm=="linked":install(work/"layout/flex/src",True)
    env["CARGO_TARGET_DIR"]=str(OUT/("target-"+name))
    src=work/"layout/flex/src"
    api=work/"layout/api/src/job/cold.rs"
    assert api.resolve().is_relative_to(work.resolve())
    for p,extra in [(api,(BASE/"factory.rs").read_text()),
                    (src/"simple_inline/support.rs",(BASE/"bench.rs").read_text()),
                    (src/"simple_inline.rs","pub use support::bench_support;"),(src/"lib.rs","pub use simple_inline::bench_support;")]:
        with p.open("a") as f:f.write("\n"+extra+"\n")
    for i,n in enumerate(("simple_line","absolute_layout")):
        (src.parent/f"examples/{n}.rs").write_text("fn main(){exact_layout_flex::bench_support("+str(i)+")}\n")
    log=run("cargo","build","--offline","--locked","--release","--jobs","1","-p","exact-layout-flex",
            "--example","simple_line","--example","absolute_layout","--example","share_edges","--message-format=json",
            cwd=work,env=env,log=name+"-build.log")
    files=[json.loads(x) for x in log.stdout.splitlines() if x.startswith("{")]
    exe={r["target"]["name"]:r["executable"] for r in files if r.get("executable")}
    assert set(exe)=={"simple_line","absolute_layout","share_edges"}
    return exe

def drivers():
    library("supportperfabi")
    stock=build("shipping")
    matched=build("matched")
    linked=build("linked")
    images=(stock,stock,matched,linked)
    records=[]
    for name in ("simple_line","absolute_layout","share_edges"):
        paths=[p[name] for p in images]
        print(name,"bytes",*[Path(p).stat().st_size for p in paths])
        if name!="share_edges":
            results=[run(p,"check").stdout.strip().split() for p in paths]
            print(name,"checksum, item and line bytes",results)
            assert len({r[0] for r in results})==1
        for i in range(-4,20):
            v=[None]*4
            for j in range(4):
                a=(i+j)%4
                v[a]=sample(paths[a])
            if i>=0:records.append([name,i,*[r[0] for r in v],*[r[1] for r in v]])
    path=OUT/"support-drivers.csv"
    with path.open("w") as f:
        w=csv.writer(f,lineterminator="\n")
        w.writerow("workload,pair,rust_ns,control_ns,matched_ns,k_ns,rust_peak,control_peak,matched_peak,k_peak".split(","))
        w.writerows(records)
    rows=list(csv.DictReader(path.read_text().splitlines()))
    print(path.read_text())
    report(rows)
    for name in stock:
        r=sorted(int(x["k_ns"])/int(x["matched_ns"]) for x in rows if x["workload"]==name)
        print(name,"K / matched",r[5],statistics.median(r),r[14])

if __name__=="__main__":
    drivers()
