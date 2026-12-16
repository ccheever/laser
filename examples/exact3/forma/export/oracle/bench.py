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
            with subprocess.Popen([binary,key],stdout=subprocess.PIPE,text=True) as child:
                answer=child.stdout.read()
                _,status,usage=os.wait4(child.pid,0)
                child.returncode=os.waitstatus_to_exitcode(status)
                assert child.returncode==0
            ns,count,digest=map(int,answer.split())
            if control is None: control=count,digest
            assert control==(count,digest) and count
            rss=usage.ru_maxrss*(1 if sys.platform=="darwin" else 1024)
            row[key]=dict(ns=ns,rss_bytes=rss)
        samples.append(row)
        print(json.dumps(row),flush=True)
    c.stage.update(workload="context pairs and side tags",samples=samples,operations=count,checksum=digest)
