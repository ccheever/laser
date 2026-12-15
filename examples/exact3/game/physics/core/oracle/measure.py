import resource,subprocess,sys
subprocess.run([sys.argv[1]],check=True)
rss=resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
print(rss if sys.platform=='darwin' else rss*1024,'maximum resident set size in bytes')
