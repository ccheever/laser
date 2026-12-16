"""After check.sh, measure the tuple stage of forma::svgs."""
from pathlib import Path
import os, json, re, shutil, subprocess, statistics
w=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'forma_server'
shutil.copy('oracle/path_bench.rs',w)
subprocess.run(['rustc','--edition=2021','-O','path_bench.rs','-L','.','-lstatic=server','-o','path_bench'],cwd=w,check=True)
samples=subprocess.check_output(['./path_bench'],text=True,cwd=w)
rows=[list(map(int,line.split(','))) for line in samples.splitlines()]
assert len(rows)==12
def stats(index):
    times=[row[index]/row[1] for row in rows[1:]]
    return dict(median=statistics.median(times),range=[min(times),max(times)])
rss={}
for name in ('rust','k'):
    result=subprocess.run(['/usr/bin/time','-l','./path_bench',name],text=True,cwd=w,capture_output=True,check=True)
    rss[name]=int(re.search(r'(\d+)\s+maximum resident set size',result.stderr)[1])
data=dict(workload='2048 rounds of 32 path tuples including cloning, ordering, dedup and equality',
          raw_columns=['pair','rust_ns','k_ns','rust_control_ns'],rows=rows,warmup_pairs=1,
          k=stats(2),control=stats(3),max_process_rss_bytes=rss)
Path('path-baseline.json').write_text(json.dumps(data,indent=2)+'\n')
print(data)
