"""Measure the benchmark child alone in a fresh process."""
import resource,subprocess,sys
subprocess.run([sys.argv[1]],check=True)
rss=resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
print("combined_peak_rss_bytes",rss if sys.platform=="darwin" else rss*1024)
