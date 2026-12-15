"""One child per measurement. Darwin reports bytes and Linux reports KiB."""
import resource
import subprocess
import sys

subprocess.run(sys.argv[1:], check=True)
rss = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
print((rss+1023)//1024 if sys.platform=="darwin" else rss)
