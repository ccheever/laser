import json, re, sys, os, subprocess
from pathlib import Path
import check as c

def run(local):
    folder=c.target_dir/"forma-group-export/stock"
    ex=folder/"forma/examples/export"
    main=(ex/"main.rs").read_text().split("fn main(){samples::harvest()}")[0]
    main=main.replace("fn named(s:", "pub fn named(s:")
    c.write(ex/"main.rs",main+(local/"bench.rs").read_text())
    c.run("rustc","--edition=2021","--crate-name=export_k","--crate-type=rlib","-O",c.abi/"forma.rs","-o",c.abi/"libexport_k.rlib")
    c.cargo(folder,"rustc","-p","exact-forma","--example","export","--","--extern","export_k="+str(c.abi/"libexport_k.rlib"),"-Lnative="+str(c.abi),"-lstatic=forma")
    binary=c.target_dir/"release/examples/export"
    samples=[]
    control=None
    for i in range(9):
        row={}
        order=["stock","k","control"]
        order=order[i%3:]+order[:i%3]
        for key in (order if i%2 else reversed(order)):
            cmd=["/usr/bin/time","-l" if sys.platform=="darwin" else "-v",str(binary),key]
            p=subprocess.run(cmd,capture_output=True,text=True,check=True,env=dict(os.environ,LC_ALL="C"))
            ns,count,digest=map(int,p.stdout.split())
            if control is None: control=count,digest
            assert control==(count,digest) and count
            if sys.platform=="darwin":
                rss=int(re.search(r"(\d+)\s+maximum resident set size",p.stderr)[1])
            else:
                rss=1024*int(re.search(r"Maximum resident set size \(kbytes\):\s*(\d+)",p.stderr)[1])
            row[key]=dict(ns=ns,rss_bytes=rss)
        samples.append(row)
        print(json.dumps(row),flush=True)
    c.stage.update(workload="context pairs and side tags",samples=samples,operations=count,checksum=digest)
    c.write(local.parent/"baseline.json",json.dumps(c.report,indent=2)+"\n")
