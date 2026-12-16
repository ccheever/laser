"""Measure parse and CSS publication through the real Rust interface."""
import re, shutil, subprocess, sys
from pathlib import Path
from statistics import median

def sample(binary):
    # A fork of this Python process would include its heap high-water mark.
    mac=sys.platform=="darwin"
    cmd=[shutil.which("time")]+(["-l"] if mac else ["-f","%M"])+[binary]
    proc=subprocess.run(cmd,capture_output=True,check=True,text=True)
    *lines,totals=proc.stdout.splitlines()
    ns,checksum=map(int,totals.split())
    rss=int(re.search(r"(\d+)\s+maximum resident set size",proc.stderr)[1]) if mac else int(proc.stderr.strip())*1024
    return dict(ns=ns,rss_bytes=rss), (lines,checksum)

def measure(c,env):
    c.stage = c.report['rung3']
    binaries={}
    for folder in ('stock','integrated'):
        ex=c.work/folder/'kernel/style/examples'
        shutil.copy(Path(__file__).with_name('bench.rs'),ex)
        c.cargo(folder,'build','-p','exact-kernel-style','--example','bench',env=env if folder=='integrated' else None)
        binaries[folder]=c.target/folder/'release/examples/bench'
    binaries['control']=binaries['stock']
    expected=sample(binaries['stock'])[1]
    assert sample(binaries['integrated'])[1]==expected
    pairs=[]
    for i in range(9):
        order=list(binaries)
        order=order[i%3:]+order[:i%3]
        if i%2: order.reverse()
        row={}
        for name in order:
            row[name],answers=sample(binaries[name])
            assert answers==expected
        print(row,flush=True)
        pairs.append(row)
    c.report['workload']=dict(name='ordered gradient parsing and canonical CSS',iterations=3000,
        warmup=100,answers=expected,raw=pairs,
        median_ns={k:median(r[k]['ns'] for r in pairs) for k in binaries},
        paired_ratio=median(r['integrated']['ns']/r['stock']['ns'] for r in pairs),
        peak_rss_bytes={k:max(r[k]['rss_bytes'] for r in pairs) for k in binaries})
