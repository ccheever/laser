"""Peak resident memory of the single-process oracle in bytes, including the runtime."""
import os
import resource
import subprocess
import sys
subprocess.run([sys.argv[1],'bench'],check=True,stdout=subprocess.DEVNULL,env=dict(os.environ,DERIVES_MEMORY=sys.argv[2]))
print(resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss*(1 if sys.platform=='darwin' else 1024))
