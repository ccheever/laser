"""Measure only the test process, excluding compilation."""
import json, re, resource, statistics, subprocess, sys

log=subprocess.check_output([sys.argv[1],'--exact','event_direct::publish','--nocapture'],
                            text=True,cwd=sys.argv[2])
assert '1 passed' in log
rss=resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss*(1 if sys.platform=='darwin' else 1024)
groups={}
for name in ('rows','haptic','shortcuts','tooltip','events','all','commands','focus','ink'):
    rows=[list(map(int,t)) for t in re.findall(r'sample '+name+r' (\d+) (\d+) (\d+)',log)]
    assert len(rows)==15
    diff=sorted(100*(k/r-1) for r,k,c in rows)
    groups[name]=dict(samples=rows,median_delta_pct=statistics.median(diff),
        median_interval_pct=[diff[3],diff[-4]],
        control_pct=statistics.median(100*(c/r-1) for r,k,c in rows))
print(json.dumps(dict(repetitions=512,columns=['rust_ns','k_ns','rust_control_ns'],
    profile='test with opt-level=3 for exact-static-web, normal test dependencies, K release',
    combined_peak_rss_bytes=rss,groups=groups)))
