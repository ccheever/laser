import json, os, re, subprocess, sys, shutil
from pathlib import Path

def benchmark(c, stock, local):
    path=stock/'forma/examples'
    app=path/'bench_edit'
    shutil.copytree(stock/'forma/src',app)
    c.write(app/'main.rs',(app/'lib.rs').read_text()+'\n'+(local/'bench.rs').read_text())
    interface=c.abi/'libk.rlib'
    c.run('rustc','--edition=2021','--crate-type=rlib','--crate-name=k','-O',c.abi/'forma.rs','-o',interface)
    c.cargo(stock,'rustc','-p','exact-forma','--example','bench_edit','--','--extern','k='+str(interface),'-Lnative='+str(c.abi),'-lstatic=forma')
    binary=Path(os.environ['CARGO_TARGET_DIR'])/'release/examples/bench_edit'
    samples=[]
    control=None
    for i in range(5):
        row={}
        for key in (['stock','k','control'] if i%2==0 else ['control','k','stock']):
            args=[shutil.which('time'),'-l' if sys.platform=='darwin' else '-v',binary,key]
            p=subprocess.run(args,capture_output=True,text=True,check=True,env=dict(os.environ,LC_ALL='C'))
            ns,n,h=map(int,p.stdout.split())
            if control is None: control=n,h
            assert control==(n,h)
            if sys.platform=='darwin':
                rss=int(re.search(r'(\d+)\s+maximum resident set size',p.stderr)[1])
            else:
                rss=1024*int(re.search(r'Maximum resident set size \(kbytes\):\s*(\d+)',p.stderr)[1])
            row[key]=dict(ns=ns,rss_bytes=rss)
        print(json.dumps(row),flush=True)
        samples.append(row)
    c.stage.update(workload='role_key',operations=n,checksum=h,samples=samples)
