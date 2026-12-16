"""Measure each process directly. BSD and Linux time have different flags."""
import os
import shutil
import statistics
import subprocess
import sys
import tempfile
from driver import c


def sample(path):
    with tempfile.TemporaryFile() as output:
        child=subprocess.Popen([path], stdout=output)
        _,status,usage=os.wait4(child.pid,0)
        child.returncode=os.waitstatus_to_exitcode(status)
        assert child.returncode==0
        output.seek(0)
        *lines,totals=output.read().decode().splitlines()
    ns,checksum=map(int,totals.split())
    factor=1 if sys.platform=='darwin' else 1024
    return (lines,checksum),dict(ns=ns,peak_rss_bytes=usage.ru_maxrss*factor)


def bench(env):
    c.stage=c.report['setup']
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
