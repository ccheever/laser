import csv
import json
import shutil
from pathlib import Path
from adapter.integrate import prepare
from edge_bench import build, sample
from geo_bench import report
from workspace import FLEX,OUT,RUST,run
from check import BASE,adapt
from check import library


def layout():
    library("layoutperfabi")
    work,env=prepare("geolayoutperf","layoutperfabi")
    src=work/"layout/flex/src"
    adapt(src)
    env["CARGO_TARGET_DIR"]=str(OUT/"target-geolayoutperf")
    example=src.parent/"examples/layout_baseline"
    for name in ("stock","ported"):
        target=example/name
        target.mkdir(exist_ok=True,parents=True)
        for module in ("geometry.rs","alignment.rs","resume.rs"):
            shutil.copyfile((src if name=="ported" else FLEX/"src")/module,target/module)
    shutil.copyfile(BASE/"bench.rs",example/"main.rs")
    shutil.copyfile(FLEX/"src/resume.rs",example/"matched.rs")
    modules=["geometry","alignment","resume"]
    (example/"stock/mod.rs").write_text("".join("pub mod "+s+";\n" for s in modules))
    for module in modules:
        p=example/"stock"/(module+".rs")
        p.write_text(p.read_text().replace("crate::layout::SourceOrder","super::geometry::SourceOrder").replace("crate::","super::"))
    log=run("cargo","build","--release","--locked","--offline","-p","exact-layout-flex",
            "--jobs","1","--example","layout_baseline","--message-format=json",cwd=work,env=env,log="layout-bench-build.log")
    artifacts=[json.loads(x) for x in log.stdout.splitlines() if x.startswith("{")]
    [exe]=[r["executable"] for r in artifacts if r.get("executable") and r["target"]["name"]=="layout_baseline"]
    raw=run(exe).stdout
    print(raw)
    data=raw.split("\n",1)[1]
    (OUT/"layout-samples.csv").write_text(data)
    report(list(csv.DictReader(data.splitlines())))
    stock=build(RUST,{})
    linked=build(work,env)
    print("edge images",Path(stock).stat().st_size,Path(linked).stat().st_size)
    pairs=[]
    for i in range(-4,20):
        v=[None]*3
        for j in range(3):
            a=(i+j)%3
            v[a]=sample(linked if a==2 else stock)
        if i>=0:
            pairs.append(["layout_edge",i,*[x[0] for x in v],*[x[1] for x in v]])
    with (OUT/"layout-edges.csv").open("w") as f:
        w=csv.writer(f,lineterminator="\n")
        w.writerow("workload,pair,rust_ns,control_ns,k_ns,rust_peak,control_peak,k_peak".split(","))
        w.writerows(pairs)
    raw=(OUT/"layout-edges.csv").read_text()
    print(raw)
    report(list(csv.DictReader(raw.splitlines())))

if __name__=="__main__":
    layout()
