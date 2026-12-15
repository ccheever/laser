import subprocess,sys,resource,json
if len(sys.argv)>1:
    r=subprocess.check_output(["./bench",*sys.argv[1:]])
    print(json.dumps([int(r),resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss]))
else:
    def sample(kind):
        return json.loads(subprocess.check_output([sys.executable,__file__,kind]))
    for n in range(9):
        print(json.dumps({k:sample(k) for k in (["rust","k","noise"] if n%2==0 else ["k","rust","noise"])}))
