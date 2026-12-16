import json, os, sys
from pathlib import Path


def baseline(work,ws,run,report):
    abi = work/"abi"
    os.environ["HISTORY_ABI"] = str(abi/"session.rs")
    path = ws/"session/examples/history_bench.rs"
    path.parent.mkdir(exist_ok=True)
    path.write_bytes(Path("oracle/bench.rs").read_bytes())
    try:
        run("cargo","rustc","--offline","--locked","-p","exact-session","--example","history_bench",
            "--","-Copt-level=3","-L",abi,"-lstatic=session",cwd=ws)
    finally:
        path.unlink()
    exe = work.parent/"debug/examples/history_bench"
    samples = []
    for i in range(10):
        pair = {}
        for arm in (("rust","k") if i%2==0 else ("k","rust")):
            # A fresh monitor per arm isolates the child's high-water mark.
            p = run("python3","-c",MONITOR,exe,arm)
            ns,total,rows,rss = map(int,p.stdout.split())
            assert total==750000
            pair[arm] = dict(ns=ns,checksum=total,row_bytes=rows,peak_rss_bytes=rss)
        if i:
            samples.append(pair)
            print(json.dumps(pair),flush=True)
    report["bench"].update(workload="Between::call presence, four prebuilt rows",calls=1000000,samples=samples)
    Path("bench.json").write_text(json.dumps(report,indent=2)+"\n")


MONITOR = """import resource,subprocess,sys
print(subprocess.check_output(sys.argv[1:],text=True).strip())
print(resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss*(1 if sys.platform=="darwin" else 1024))
"""
