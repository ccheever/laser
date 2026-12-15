import json
import os
from pathlib import Path
import platform
import subprocess

def bench(build,cmd,run,evidence):
    run(*cmd,"--extern","p3_bridge=libp3_bridge.rlib",Path.cwd()/"oracle/bench.rs","-o","bench")
    samples=[]
    for n in range(9):
        sample={}
        for who in (["k","rust"] if n%2 else ["rust","k"]):
            p=subprocess.Popen(["./bench",who],cwd=build,stdout=subprocess.PIPE,text=True)
            _,status,usage=os.wait4(p.pid,0)
            p.returncode=os.waitstatus_to_exitcode(status)
            assert p.returncode==0
            ns,checksum=map(int,p.stdout.read().split())
            rss=usage.ru_maxrss*(1 if platform.system()=="Darwin" else 1024)
            sample[who]=dict(ns=ns,process_peak_bytes=rss,checksum=checksum)
        assert sample["k"]["checksum"]==sample["rust"]["checksum"]
        samples.append(sample)
        print(sample,flush=True)
    evidence.update(workload="friction",calls=1000012,samples=samples)
    Path("bench.json").write_text(json.dumps(evidence,indent=2)+"\n")
