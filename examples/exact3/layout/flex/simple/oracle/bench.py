"""Whole-program time and peak RSS with a second copy of the shipping arm."""
import csv,json,statistics
from pathlib import Path
from adapter.integrate import prepare
from check import BASE,install,library,patch
from edge_bench import sample
from geo_bench import report
from workspace import OUT,mirror,run

def build(arm):
    name="geosimple"+arm
    if arm=="shipping":
        work=mirror(name)
        from geo import project
        project(work)
        env={}
    else:
        work,env=prepare(name,"simpleperfabi")
        (install if arm=="linked" else patch.install)(work/"layout/flex/src",True)
    env["CARGO_TARGET_DIR"]=str(OUT/("target-"+name))
    src=work/"layout/flex/src"
    api=work/"layout/api/src/job/cold.rs"
    assert api.resolve().is_relative_to(work.resolve())
    scene="fn inline_case("+(BASE/"samples.rs").read_text().split("fn inline_case(")[1].split("#[test]")[0]
    for p,extra in [(api,(patch.support.BASE/"factory.rs").read_text()),
                    (src/"simple_inline.rs",scene+"\n"+(BASE/"bench.rs").read_text()),
                    (src/"lib.rs","pub use simple_inline::bench_inline;")]:
        with p.open("a") as f:f.write("\n"+extra+"\n")
    for i,n in enumerate(("inline_rows","inline_columns")):
        (src.parent/f"examples/{n}.rs").write_text("fn main(){exact_layout_flex::bench_inline("+str(i)+")}\n")
    log=run("cargo","build","--offline","--locked","--release","--jobs","1","-p","exact-layout-flex",
            "--example","inline_rows","--example","inline_columns","--example","share_edges","--message-format=json",
            cwd=work,env=env,log=name+"-build.log")
    files=[json.loads(x) for x in log.stdout.splitlines() if x.startswith("{")]
    exe={r["target"]["name"]:r["executable"] for r in files if r.get("executable")}
    assert set(exe)=={"inline_rows","inline_columns","share_edges"}
    return exe

def drivers():
    library("simpleperfabi")
    stock=build("shipping")
    matched=build("matched")
    linked=build("linked")
    images=(stock,stock,matched,linked)
    records=[]
    for name in ("inline_rows","inline_columns","share_edges"):
        paths=[p[name] for p in images]
        print(name,"bytes",*[Path(p).stat().st_size for p in paths])
        if name!="share_edges":
            results=[run(p,"check").stdout.strip().split() for p in paths]
            print(name,"workload and fixture checksums",results)
            assert len({tuple(r) for r in results})==1 and len(results[0])==2
        for i in range(-4,20):
            v=[None]*4
            for j in range(4):
                a=(i+j)%4
                v[a]=sample(paths[a])
            if i>=0:records.append([name,i,*[r[0] for r in v],*[r[1] for r in v]])
    path=OUT/"simple-drivers.csv"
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
