"""Whole-program time and peak RSS with a second copy of the shipping arm."""
import csv,json,statistics
from pathlib import Path
from adapter.integrate import prepare
from check import BASE,install,library,adapt
from edge_bench import sample
from geo_bench import report
from workspace import OUT,mirror,run

def build(arm):
    name="geoframe"+arm
    if arm=="shipping":
        work=mirror(name)
        from geo import project
        project(work)
        env={}
    else:
        work,env=prepare(name,"frameperfabi")
        src=work/"layout/flex/src"
        if arm in ("linked","tuned"): install(src,True)
        else: adapt(src)
        if arm=="tuned":
            for path,fn in [("layout.rs","route"),("layout.rs","dispatch"),("lib.rs","f_run")]:
                file=src/path
                token="\nfn "+fn+"("
                body=file.read_text()
                assert body.count(token)==1
                file.write_text(body.replace(token,"\n#[inline(always)]"+token))
    env["CARGO_TARGET_DIR"]=str(OUT/("target-"+name))
    examples=work/"layout/flex/examples"
    assert examples.resolve().is_relative_to(work.resolve())
    for n,source in [("pool","bench.rs"),("moved","parse_bench.rs")]:
        (examples/(n+".rs")).write_text((BASE/source).read_text())
    log=run("cargo","build","--offline","--locked","--release","--jobs","1","-p","exact-layout-flex",
            "--example","pool","--example","moved","--example","share_edges","--message-format=json",
            cwd=work,env=env,log=name+"-build.log")
    files=[json.loads(x) for x in log.stdout.splitlines() if x.startswith("{")]
    exe={r["target"]["name"]:r["executable"] for r in files if r.get("executable")}
    assert set(exe)=={"pool","moved","share_edges"}
    return exe

def drivers(tune=False):
    library("frameperfabi")
    stock=build("shipping")
    matched=build("matched")
    linked=build("linked")
    images=(stock,stock,matched,linked)
    labels=["rust","control","matched","k"]
    if tune:
        images=images+(build("tuned"),)
        labels.append("tuned")
    width=len(images)
    records=[]
    for name in ("pool","moved","share_edges"):
        paths=[p[name] for p in images]
        print(name,"bytes",*[Path(p).stat().st_size for p in paths])
        if name!="share_edges":
            results=[run(p,"check").stdout.strip().split() for p in paths]
            print(name,"workload and fixture checksums",results)
            assert len({tuple(r) for r in results})==1 and len(results[0])==1
        for i in range(-width,20):
            v=[None]*width
            for j in range(width):
                a=(i+j)%width
                v[a]=sample(paths[a])
            if i>=0:records.append([name,i,*[r[0] for r in v],*[r[1] for r in v]])
    path=OUT/("frame-tuned.csv" if tune else "frame-drivers.csv")
    with path.open("w") as f:
        w=csv.writer(f,lineterminator="\n")
        w.writerow(["workload","pair"]+[name+"_"+unit for unit in ("ns","peak") for name in labels])
        w.writerows(records)
    rows=list(csv.DictReader(path.read_text().splitlines()))
    print(path.read_text())
    report(rows)
    for name in stock:
        r=sorted(int(x["k_ns"])/int(x["matched_ns"]) for x in rows if x["workload"]==name)
        print(name,"K / matched",r[5],statistics.median(r),r[14])

if __name__=="__main__":
    import sys
    drivers("tune" in sys.argv)
