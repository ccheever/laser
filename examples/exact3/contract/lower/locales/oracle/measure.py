"""Measure only the paired driver. Darwin reports bytes, Linux reports KiB."""
import resource, subprocess, sys
subprocess.run(sys.argv[1:],check=True)
rss=resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
print('peak_rss_kib='+str(rss//1024 if sys.platform=='darwin' else rss))
