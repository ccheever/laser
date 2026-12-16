import json
import os
from pathlib import Path
import platform
import statistics
import subprocess


def bench(work,report):
    def sample(arm):
        with (work/"sample").open("w") as f:
            p=subprocess.Popen(["./compare",arm],cwd=work,stdout=f)
            _,status,r=os.wait4(p.pid,0)
            p.returncode=os.waitstatus_to_exitcode(status)
            assert p.returncode==0
        ns,total=map(int,(work/"sample").read_text().split())
        return dict(ns=ns,checksum=total,peak_kib=r.ru_maxrss//(1024 if platform.system()=="Darwin" else 1))
    pairs=[]
    for i in range(10):
        pair={a:sample(a) for a in (["k","rust"] if i%2 else ["rust","k"])}
        assert pair["k"]["checksum"]==pair["rust"]["checksum"]>0
        print(pair,flush=True)
        if i: pairs.append(pair)
    report.update(pairs=pairs,workload="colour, 250000 lookups, first pair warmup",
                  median_ratio=statistics.median(p["k"]["ns"]/p["rust"]["ns"] for p in pairs))
    Path("baseline.json").write_text(json.dumps(report,indent=2)+"\n")
