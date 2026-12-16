"""Use the lead's release assembly. time measures a single child on Linux and macOS."""
import os, re, shutil, subprocess, sys
from pathlib import Path
from statistics import median

here = Path(__file__).resolve().parent
sys.path.insert(0,str(here.parents[1]/'oracle'))
import check

def sample(program):
    darwin=sys.platform=='darwin'
    p=subprocess.run([shutil.which("time"),"-l" if darwin else "-v",program],
                     env=dict(os.environ,LC_ALL="C"),capture_output=True,check=True,text=True)
    pattern=r"(\d+)\s+maximum resident set size" if darwin else r"Maximum resident set size \(kbytes\): (\d+)"
    rss=int(re.search(pattern,p.stderr)[1])*(1 if darwin else 1024)
    lines=p.stdout.splitlines()
    ns,checksum=map(int,lines.pop().split())
    return (lines,checksum),dict(ns=ns,peak_rss_bytes=rss)

def benchmark(work,cargo,env,report):
    report['workloads']={}
    for name,file in [('position_try',Path('oracle/bench.rs')),('option_label',here/'labels.rs')]:
        bins={}
        for folder in ('stock','integrated'):
            shutil.copy(file,work/folder/'kernel/style/examples')
            cargo(folder,'build','-p','exact-kernel-style','--example',file.stem,
                  env=env if folder=='integrated' else None)
            bins[folder]=check.target/folder/'release/examples'/file.stem
        bins['control']=bins['stock']
        expected=sample(bins['stock'])[0]
        assert len(expected[0])==7 and sample(bins['integrated'])[0]==expected
        samples=[]
        for i in range(9):
            order=list(bins)
            order=order[i%3:]+order[:i%3]
            if i%2:order.reverse()
            row={}
            for key in order:
                answers,row[key]=sample(bins[key])
                assert answers==expected
            samples.append(row)
            print(name,row,flush=True)
        report['workloads'][name]=dict(calls=140000,warmup=7000,outputs=expected,samples=samples,
            paired_change_pct=median(100*(r['integrated']['ns']/r['stock']['ns']-1) for r in samples))

