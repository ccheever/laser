"""Measure only the benchmark child, excluding Cargo and the compiler."""
import resource
import subprocess
import sys

subprocess.run(sys.argv[1:], check=True)
rss = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
if sys.platform == "darwin":
    rss //= 1024
print(f"VmHWM: {rss} KiB")
