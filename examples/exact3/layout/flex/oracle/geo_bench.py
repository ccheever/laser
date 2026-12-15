"""Whole geometry comparison through the original interface."""
import csv
import json
from pathlib import Path
import shutil
import statistics
from adapter.integrate import prepare
from edge_bench import build, sample
from geo_gate import library
from workspace import FLEX, HERE, OUT, RUST, run


def report(rows):
    for name in sorted({r["workload"] for r in rows}):
        data = [r for r in rows if r["workload"] == name]
        assert len(data) == 20
        print(name, "medians", {col:statistics.median(int(r[col]) for r in data)
                                for col in data[0] if col.endswith(("_ns","_peak"))})
        for key in ("control_ns", "k_ns"):
            values = sorted(100*(int(r[key])/int(r["rust_ns"])-1) for r in data)
            print(name,key,"percent",values[5],statistics.median(values),values[14])


def measure():
    library()
    work, env = prepare("geoperf")
    env["CARGO_TARGET_DIR"] = str(OUT / "target-geoperf")
    example = work / "layout/flex/examples/fx_geometry"
    example.mkdir(exist_ok=True)
    shutil.copyfile(HERE / "oracle/geo_bench.rs", example / "main.rs")
    shutil.copyfile(FLEX / "src/geometry.rs", example / "fx_stock.rs")
    shutil.copyfile(work / "layout/flex/src/geometry.rs", example / "fx_port.rs")
    log = run("cargo","build","--jobs","1","--release","--locked","--offline","-p","exact-layout-flex",
              "--example","fx_geometry","--message-format=json",cwd=work,env=env,log="geo-bench-build.log")
    results=[json.loads(x) for x in log.stdout.splitlines() if x.startswith("{")]
    [exe]=[r["executable"] for r in results if r.get("executable") and r["target"]["name"]=="fx_geometry"]
    result=run(exe).stdout
    print(result)
    rows=result.split("workload,pair,",1)[1]
    (OUT/"geo-samples.csv").write_text("workload,pair," + rows)
    report(list(csv.DictReader(("workload,pair," + rows).splitlines())))
    stock = build(RUST,{})
    linked = build(work,env)
    print("geometry edge images",Path(stock).stat().st_size, Path(linked).stat().st_size)
    pairs = []
    for i in range(-4,20):
        v=[None]*3
        for j in range(3):
            a=(i+j)%3
            v[a]=sample(linked if a==2 else stock)
        if i>=0:
            pairs.append(["geo_edge",i,*[x[0] for x in v],*[x[1] for x in v]])
    with (OUT/"geo-edges.csv").open("w") as f:
        w=csv.writer(f,lineterminator="\n")
        w.writerow("workload,pair,rust_ns,control_ns,k_ns,rust_peak,control_peak,k_peak".split(","))
        w.writerows(pairs)
    raw=(OUT/"geo-edges.csv").read_text()
    print(raw)
    report(list(csv.DictReader(raw.splitlines())))


if __name__ == "__main__":
    measure()
