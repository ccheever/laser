import json, os, resource, sys
from pathlib import Path
from check import run, work, here, native, join, build
import shutil

def bench():
    shutil.copyfile("oracle/bench.rs",work/"bench.rs")
    run(["rustc","--edition=2021","-O","bench.rs","-L","native=.","-l","static=fields","-o","bench"])
    samples=[]
    for i in range(7):
        sample={}
        for arm in (["rust","k","control"] if i%2==0 else ["k","rust","control"]):
            # wait4 reports the individual child's high water mark.
            out=work/"sample"
            with out.open("wb") as f:
                pid=os.fork()
                if not pid:
                    os.dup2(f.fileno(),1)
                    os.execl(work/"bench","bench",arm)
                _,status,usage=os.wait4(pid,0)
                assert status==0
            ns,checksum=map(int,out.read_text().split())
            sample[arm]=dict(ns=ns,checksum=checksum,peak_bytes=usage.ru_maxrss*(1 if sys.platform=="darwin" else 1024))
        assert len({arm["checksum"] for arm in sample.values()})==1
        assert 0 < checksum < 500_000
        samples.append(sample)
    data=dict(workload="500000 checked 64-row field budgets",pairs=samples)
    print(json.dumps(data))
    (work/"reports"/"benchmark.json").write_text(json.dumps(data,indent=2)+"\n")
