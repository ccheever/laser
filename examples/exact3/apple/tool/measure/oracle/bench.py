from pathlib import Path
import json, resource, subprocess, shutil, sys

def bench(run,work,flags):
    shutil.copy("oracle/bench.rs",work)
    run(["rustc","--edition=2021","-O","bench.rs",*flags,"-L.","-lstatic=measure","-o","bench"])
    samples=[]
    for i in range(7):
        sample={}
        for name in (["Rust","K"] if i%2==0 else ["K","Rust"]):
            p=subprocess.Popen(["./bench",name],cwd=work,stdout=subprocess.PIPE)
            pid,status,usage=__import__("os").wait4(p.pid,0)
            assert status==0
            p.returncode=0
            sample[name]=dict(ns=int(p.stdout.read()),rss_bytes=usage.ru_maxrss*(1 if sys.platform=="darwin" else 1024))
        samples.append(sample)
        print(sample)
    Path("bench.json").write_text(json.dumps(dict(workload="100000 launch schedules",samples=samples),indent=2)+"\n")
