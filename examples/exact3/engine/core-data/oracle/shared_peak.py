"""Use a fresh parent per sample so earlier builds cannot set the high-water mark."""
import resource, subprocess, sys

answer=subprocess.check_output(sys.argv[1:],text=True).strip()
peak=resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
print(answer,peak if sys.platform=='darwin' else peak*1024)
