"""Separate process so compiler RSS cannot contribute to the benchmark RSS."""
import json,resource,subprocess,sys

samples=subprocess.check_output([sys.argv[1]],text=True)
scale=1 if sys.platform=='darwin' else 1024
rss=resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss*scale
print(json.dumps({'peak_rss_bytes':rss,'samples':[list(map(int,line.split())) for line in samples.splitlines()]}))
