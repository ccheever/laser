import shutil, sys, subprocess, re
from statistics import median

def bench(c, env):
    bins={}
    for name in ("stock","integrated"):
        ex=c.work/name/"kernel/style/examples"
        shutil.copy("roles/oracle/bench.rs",ex)
        c.cargo(name,"build","-p","exact-kernel-style","--example","bench",
                env=env if name=="integrated" else None)
        bins[name]=c.target/name/"release/examples/bench"
    samples=[]
    expected=None
    mac=sys.platform=="darwin"
    for i in range(9):
        names=["stock","integrated","control"]
        order=names[i%3:]+names[:i%3]
        if i%2: order.reverse()
        sample={}
        for name in order:
            p=subprocess.run([shutil.which("time"),"-l" if mac else "-v",bins.get(name,bins["stock"])],
                             text=True,capture_output=True,check=True)
            *values,totals=p.stdout.splitlines()
            ns,check=map(int,totals.split())
            if expected is None: expected=values,check
            assert expected==(values,check)
            pattern=r"(\d+)\s+maximum resident set size" if mac else r"Maximum resident set size \(kbytes\):\s*(\d+)"
            rss=int(re.search(pattern,p.stderr)[1])*(1 if mac else 1024)
            sample[name]=dict(ns=ns,peak_rss_bytes=rss)
        samples.append(sample)
        print(sample,flush=True)
    c.report.update(workload="role names and browser spellings",calls=10000*len(values),
                    warmup=1000*len(values),samples=samples,outputs=expected,
                    median_ns={n:median(s[n]["ns"] for s in samples) for n in names},
                    median_peak_rss={n:median(s[n]["peak_rss_bytes"] for s in samples) for n in names})
