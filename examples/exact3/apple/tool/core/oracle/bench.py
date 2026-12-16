import json, random, resource, statistics, subprocess, sys

if len(sys.argv)>1:
    ns,total=map(int,subprocess.check_output(["./bench",sys.argv[1]]).split())
    print(json.dumps([ns,resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss,total]))
else:
    def sample(k):
        return json.loads(subprocess.check_output([sys.executable,__file__,k]))
    pairs=[{k:sample(k) for k in (["rust","k","noise"] if i%2==0 else ["k","rust","noise"])} for i in range(11)]
    assert len({v[2] for p in pairs for v in p.values()})==1
    def ratio(arm):
        rng=random.Random(4112)
        r=[p[arm][0]/p["rust"][0] for p in pairs]
        b=sorted(statistics.median(rng.choices(r,k=len(r))) for _ in range(2000))
        return [statistics.median(r),b[50],b[1949]]
    print(json.dumps(dict(workload="2100000 no-std decisions",columns=["ns","maxrss","true"],raw=pairs,k_ratio=ratio("k"),noise_ratio=ratio("noise")),indent=2))
