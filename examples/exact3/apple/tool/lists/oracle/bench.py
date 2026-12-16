import json, os, shutil, subprocess, sys
from pathlib import Path

def measure(work, run):
    rows = [args for kind,*args in map(json.loads,Path('oracle/vectors.jsonl').read_text().splitlines()) if kind=='cadence']
    (work/'inputs.rs').write_text('&['+','.join(f'(&{[n/100 for n in t]}, {v})' for t,v in rows)+']')
    shutil.copyfile('oracle/bench.rs',work/'bench.rs')
    run(['rustc','--edition=2021','-O','bench.rs','-L.','-lstatic=lists'])
    samples = []
    sums = set()
    for i in range(6):
        pair = {}
        for variant in (['rust','k'] if i%2==0 else ['k','rust']):
            p = subprocess.Popen(['./bench',variant],cwd=work,stdout=subprocess.PIPE,text=True)
            output = p.stdout.read()
            _,status,usage = os.wait4(p.pid,0)
            p.returncode = os.waitstatus_to_exitcode(status)
            assert not p.returncode
            ns,checksum = map(int,output.split())
            sums.add(checksum)
            pair[variant] = dict(ns=ns,peak_bytes=usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024))
        print(pair,flush=True)
        samples.append(pair)
    assert len(sums)==1
    data = dict(workload='predecoded XCTest cadence',calls=10000*len(rows),checksum=sums.pop(),samples=samples)
    Path('oracle/baseline.json').write_text(json.dumps(data,indent=2)+'\n')
