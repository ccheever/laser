import csv, json, os, re, statistics
from pathlib import Path

def benchmark(run,root,rust,work,e):
    raw=run("cargo","build","--offline","--locked","--release","-p","exact-layout-grid",
            "--message-format=json",cwd=rust)
    libs=[Path(f) for line in raw.splitlines() if line.startswith("{")
          for f in json.loads(line).get("filenames",[]) if f.endswith(".rlib")]
    layout=next(f for f in libs if f.name.startswith("libexact_layout-"))
    native=work/"libgd_native.rlib"
    exe=work/"bench"
    run("rustc","--edition=2021","-O","-Cpanic=abort","--crate-type=rlib","--crate-name=gd_native",
        work/"geometry.rs","-Lnative="+str(work),"-lstatic=gd","-o",native,cwd=rust)
    os.environ["GRID_SRC"]=str(rust/"layout/grid/src")
    run("rustc","--edition=2021","-O","-Cpanic=abort","-Clto=thin",root/"oracle/bench.rs",
        "--extern=gd_native="+str(native),"--extern=exact_layout="+str(layout),
        *["-Ldependency="+str(d) for d in sorted({f.parent for f in libs})],"-o",exe,cwd=rust)
    data=run(exe)
    print(data,end="")
    rows=list(csv.DictReader(data.splitlines()))
    assert len(rows)==15
    Path("oracle/physical.csv").write_text(data)
    summary=dict(workload="physical alignment",iterations=500000,pairs=len(rows))
    for arm in ("rust","k","rust_control"):
        samples=[int(r[arm+"_ns"]) for r in rows]
        summary[arm+"_median_ns"]=statistics.median(samples)
        summary[arm+"_paired_ratios"]=sorted(round(v/int(r["rust_ns"]),4) for v,r in zip(samples,rows))
    for arm in ("rust","k"):
        rss=[]
        for i in range(3):
            result=run("time","-f","%M KiB",exe,arm)
            assert rows[0]["checksum"] in result
            rss.append(int(re.search(r"(\d+) KiB",result)[1]))
        summary[arm+"_peak_kib"]=rss
    print(summary)
    e["bench"]=summary
    Path("oracle/physical.json").write_text(json.dumps(e,indent=2)+"\n")
