"""Run the linked workload alone so the peak excludes Cargo and the linker."""
import resource
import subprocess
import sys

subprocess.run(sys.argv[1:],check=True)
peak=resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
print('peak_rss_bytes',peak if sys.platform=='darwin' else peak*1024)
