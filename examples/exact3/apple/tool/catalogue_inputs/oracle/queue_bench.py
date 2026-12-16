"""Measure the runner binary built by ./check.sh against pinned Rust."""
import json, os, statistics, subprocess, sys
from pathlib import Path

exe=Path(os.environ["W"])/"runner_compare"
def sample(arm):
    mac=sys.platform=='darwin'
    cmd=['/usr/bin/time']+(['-l'] if mac else ['-f','%M'])
    r=subprocess.run([*cmd,exe,'one_directory',arm],check=True,text=True,capture_output=True)
    peak=next(int(l.split()[0]) for l in r.stderr.splitlines() if not mac or 'maximum resident set size' in l)
    return [int(r.stdout),peak if mac else peak*1024]

pairs=[]
arms=['rust','k']
for i in range(9):
    pairs.append({a:sample(a) for a in arms})
    arms.reverse()
ratios=[r['k'][0]/r['rust'][0] for r in pairs]
report=dict(workload='one_directory',entries=50,iterations=10000,units=['ns','rss_bytes'],
            pairs=pairs,ratio_min_median_max=[min(ratios),statistics.median(ratios),max(ratios)])
Path('oracle/queue-pairs.json').write_text(json.dumps(report,indent=2)+'\n')
print(report['ratio_min_median_max'])
for a in arms:
    print(a,[statistics.median(r[a][i] for r in pairs) for i in range(2)])
