"""Only the benchmark binary is a child of this sampler."""
import subprocess, sys, resource
subprocess.run([sys.argv[1]],check=True)
rss=resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
print('paired benchmark peak RSS KiB',rss//1024 if sys.platform=='darwin' else rss)
