import json,os,platform,resource,subprocess,sys
# A separate process keeps compilation and the test suites out of ru_maxrss.
rows=[list(map(int,line.split())) for line in subprocess.check_output([sys.argv[1]],text=True).splitlines()]
assert len(rows)==7 and all(len(r)==3 and min(r)>0 for r in rows)
peak=resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
print(json.dumps(dict(host=platform.platform(),workload="5000 sanitized release records, eight lines each",
                      columns=['rust_ns','k_ns','rust_control_ns'],pairs=rows,
                      combined_process_peak_bytes=peak if sys.platform=='darwin' else peak*1024),indent=2))
