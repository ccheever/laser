import json,resource,subprocess,sys
out=subprocess.check_output(['./compare',sys.argv[1]],text=True)
print(json.dumps(dict(ns=[list(map(int,line.split())) for line in out.splitlines()],
                      peak_rss_bytes=resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss*(1 if sys.platform=='darwin' else 1024))))
