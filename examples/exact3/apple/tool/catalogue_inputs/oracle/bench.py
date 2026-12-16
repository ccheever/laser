import json, os, platform, statistics, subprocess
from pathlib import Path
w=Path(os.environ["W"])
def measure(arm,workload):
    rss="-l" if platform.system()=="Darwin" else "-f%m"
    args=["/usr/bin/time","-l"] if rss=="-l" else ["/usr/bin/time","-f","%M"]
    run=[w/"compare",arm] if workload=="jobs_for" else [w/"runner_compare",workload,arm]
    if workload=="recipe_batch": run=[w/"batch_bench",arm]
    if workload=="archive_rows": run=[w/"archive_bench",arm]
    p=subprocess.run([*args,*run],text=True,capture_output=True,check=True)
    peak=next(int(s.split()[0]) for s in p.stderr.splitlines() if rss!="-l" or "maximum resident set size" in s)
    return [int(p.stdout),peak if rss=="-l" else peak*1024]

def series(workload,cycles):
    rows=[]
    for i in range(9):
        order=['rust','k','control'] if i%2==0 else ['k','control','rust']
        row={arm:measure(arm,workload) for arm in order}
        print(workload,row,flush=True)
        rows.append(row)
    ratios=sorted(r['k'][0]/r['rust'][0] for r in rows)
    return dict(workload=f"{workload} {cycles} cycles",units=["ns","rss_bytes"],pairs=rows,
                median=statistics.median(ratios),range=[ratios[0],ratios[-1]])

import batch_bench, archive_compare
archive_compare.benchmark(w)
batch_bench.build(w)
primary=series("jobs_for",20000)
primary["linked"]=[series("jobs_result",20000),series("one_directory",10000),series("recipe_batch",10000),series("archive_rows",2000)]
Path('oracle/pairs.json').write_text(json.dumps(primary,indent=2)+'\n')
