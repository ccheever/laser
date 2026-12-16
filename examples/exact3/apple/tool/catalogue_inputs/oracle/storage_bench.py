"""Run against the library and the unmodified adapter of this check."""
import json, os, statistics, subprocess, sys
from pathlib import Path

work=Path(os.environ['W'])
payload=Path('oracle/adapter/payload.rs').read_text()
storage=Path('oracle/adapter/storage.rs').read_text()
(work/'storage_adapter.rs').write_text(payload[:payload.index('fn range(')]+storage[:storage.index('fn loader_list(')])
exe=work/'storage_bench'
subprocess.run(['rustc','--edition=2021','-O','oracle/storage_bench.rs','-L',work,'-lstatic=catalogue','-o',exe],check=True)

def measure(arm,n,cycles):
    darwin=sys.platform=='darwin'
    cmd=['/usr/bin/time']+(['-l'] if darwin else ['-f','%M'])
    r=subprocess.run([*cmd,exe,arm,str(n),str(cycles)],text=True,capture_output=True,check=True)
    peak=next(int(s.split()[0]) for s in r.stderr.splitlines() if not darwin or 'maximum resident set size' in s)
    return [int(r.stdout),peak if darwin else peak*1024]

report=[]
for n,cycles in [(96,500),(512,25)]:
    subprocess.run([exe,'verify',str(n),'1'],check=True)
    pairs=[]
    arms=['rust','linked','ids']
    for i in range(9):
        pairs.append({arm:measure(arm,n,cycles) for arm in arms})
        arms=arms[1:]+arms[:1]
    ratios={}
    for arm in ('linked','ids'):
        data=[p[arm][0]/p['rust'][0] for p in pairs]
        ratios[arm]=[min(data),statistics.median(data),max(data)]
    print(n,ratios,flush=True)
    report.append(dict(paths=n,cycles=cycles,units=['ns','rss_bytes'],pairs=pairs,ratio_min_median_max=ratios))
Path('oracle/storage-pairs.json').write_text(json.dumps(report,indent=2)+'\n')
