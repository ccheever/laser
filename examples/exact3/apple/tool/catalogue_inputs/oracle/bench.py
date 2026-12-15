import json, os, platform, statistics, subprocess
from pathlib import Path
w=Path(os.environ["W"])
def measure(arm):
    rss="-l" if platform.system()=="Darwin" else "-f%m"
    args=["/usr/bin/time","-l"] if rss=="-l" else ["/usr/bin/time","-f","%M"]
    p=subprocess.run([*args,w/"compare",arm],text=True,capture_output=True,check=True)
    peak=next(int(s.split()[0]) for s in p.stderr.splitlines() if rss!="-l" or "maximum resident set size" in s)
    return [int(p.stdout),peak if rss=="-l" else peak*1024]

rows=[]
for i in range(9):
    order=['rust','k','control'] if i%2==0 else ['k','control','rust']
    row={arm:measure(arm) for arm in order}
    print(row,flush=True)
    rows.append(row)
ratios=sorted(r['k'][0]/r['rust'][0] for r in rows)
Path('oracle/pairs.json').write_text(json.dumps(dict(workload="jobs_for 20000 cycles",units=["ns","rss_bytes"],pairs=rows,median=statistics.median(ratios),range=[ratios[0],ratios[-1]]),indent=2)+'\n')
