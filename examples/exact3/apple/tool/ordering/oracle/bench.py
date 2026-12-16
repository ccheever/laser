import subprocess,sys,resource,json,random,statistics
if len(sys.argv)>1:
    r=subprocess.check_output(["./bench",*sys.argv[1:]])
    print(json.dumps([int(r),resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss]))
else:
    rng=random.Random(1237001)
    def sample(kind):
        return json.loads(subprocess.check_output([sys.executable,__file__,kind,workload]))
    results={}
    for workload in ("parse","map","combined","repeated"):
        pairs=[{k:sample(k) for k in (["rust","k","noise"] if n%2==0 else ["k","rust","noise"])} for n in range(11)]
        def ratio(arm):
            data=[p[arm][0]/p["rust"][0] for p in pairs]
            boot=sorted(statistics.median(rng.choices(data,k=len(data))) for _ in range(2000))
            return [statistics.median(data),boot[50],boot[1949]]
        results[workload]=dict(raw=pairs,k_ratio=ratio("k"),noise_ratio=ratio("noise"))
    print(json.dumps(results,indent=2))
