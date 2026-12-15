import os, resource, sys, subprocess, json
from pathlib import Path

def benchmark(work,run):
    run('rustc','--edition=2021','-O','oracle/bench.rs','-L',work,'-lstatic=webdraw','-o',work/'bench')
    rows=[]
    for i in range(7):
        row={}
        for arm in (['rust','k'] if i%2==0 else ['k','rust']):
            # Isolate ru_maxrss from previous compiles and other measurements.
            sample=run(sys.executable,'oracle/bench.py',work/'bench',arm)
            row[arm]=json.loads(sample)
        print(row)
        rows.append(row)
    Path('bench.json').write_text(json.dumps(dict(workload='500 mutation.js viewport turns',samples=rows),indent=2)+'\n')

if __name__=='__main__':
    ns=int(subprocess.check_output(sys.argv[1:]))
    rss=resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
    print(json.dumps(dict(ns=ns,peak_bytes=rss if sys.platform=='darwin' else rss*1024)))
