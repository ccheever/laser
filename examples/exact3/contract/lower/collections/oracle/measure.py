"""Measure only the benchmark child, with peak RSS expressed in KiB."""
import resource
import subprocess
import sys

subprocess.run(['./bench'], check=True)
peak = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
if sys.platform == 'darwin':
    peak = (peak + 1023) // 1024
print(f'peak_rss_kib={peak}')
