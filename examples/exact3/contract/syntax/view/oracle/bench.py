import resource,subprocess,sys
subprocess.run(['./bench'],check=True)
rss=resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
if sys.platform=='darwin':rss//=1024
print('Peak RSS',rss,'KiB')
