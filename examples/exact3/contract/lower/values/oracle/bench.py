"""Measure only the benchmark child, using each host's native RSS units."""
import resource, subprocess, sys

subprocess.run(['./bench', 'bench'], check=True)
rss = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
print('maximum resident set size (bytes)', rss if sys.platform == 'darwin' else rss * 1024)
