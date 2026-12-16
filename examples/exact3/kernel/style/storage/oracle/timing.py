"""Measure each process directly. BSD and Linux time have different flags."""
import re
import shutil
import statistics
import subprocess
import sys
from driver import c


def sample(path):
    # On Linux a direct fork inherits the large verifier driver's RSS
    # high-water mark. Exec a small measurement process first.
    darwin=sys.platform=='darwin'
    flags=['-l'] if darwin else ['-f','%M']
    cmd=['/usr/bin/time',*flags,str(path)]
    result=subprocess.run(cmd,check=True,capture_output=True,text=True)
    *lines,totals=result.stdout.splitlines()
    ns,checksum=map(int,totals.split())
    if darwin:
        rss=int(re.search(r'(\d+)\s+maximum resident set size',result.stderr)[1])
    else:
        rss=int(result.stderr.strip())*1024
    assert rss>0
    return (lines,checksum),dict(ns=ns,peak_rss_bytes=rss)


def bench(env):
    c.stage=c.report['setup']
    c.stage['measurement']='/usr/bin/time '+('-l' if sys.platform=='darwin' else '-f %M')
    c.report['profile']=dict(cargo='release',lto=False,offline=True,locked=True)
    stock=c.work/'stock'
    if stock.exists():
        shutil.rmtree(stock)
    c.prepare_generator(c.workspace('stock'))
    bins={}
    for folder in ('stock','integrated'):
        shutil.copy('oracle/bench.rs', c.work/folder/'kernel/style/examples')
        c.cargo(folder,'build','-p','exact-kernel-style','--example','bench',
                env=env if folder=='integrated' else None)
        bins[folder]=c.target/folder/'release/examples/bench'
    bins['control']=bins['stock']
    expected=sample(bins['stock'])[0]
    assert len(expected[0])==7 and sample(bins['integrated'])[0]==expected
    samples=[]
    for i in range(9):
        order=list(bins)
        order=order[i%3:]+order[:i%3]
        if i%2: order.reverse()
        row={}
        for key in order:
            answers,row[key]=sample(bins[key])
            assert answers==expected
        samples.append(row)
        print(row,flush=True)
    c.report.update(workload='position-try parse, canonical CSS and drop',calls=140000,
                    warmup=7000,outputs=expected,samples=samples,
                    paired_change_pct=statistics.median(100*(r['integrated']['ns']/r['stock']['ns']-1)
                                                        for r in samples))
