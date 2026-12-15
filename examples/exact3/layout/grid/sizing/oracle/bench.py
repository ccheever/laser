import json, re, subprocess, sys

def benchmark(run, harness, rust, dst, work):
    executables=[harness(tree,name,bench=True) for tree,name in [(rust,"stock"),(dst,"integrated")]]
    def sample(index):
        # A Python fork can contribute its own memory high-water mark to wait4.
        # Have the small system time utility launch the measured process.
        if sys.platform=="darwin":
            p=subprocess.run(["time","-l",executables[index]],capture_output=True,text=True,check=True)
            rss=re.search(r"(\d+)\s+maximum resident set size",p.stderr)
            return int(p.stdout),int(rss[1])
        rss=work/"rss"
        elapsed=run("time","-f","%M","-o",rss,executables[index])
        return int(elapsed),int(rss.read_text())*1024
    for i in [0,1]:
        sample(i)
    rows=[]
    for pair in range(11):
        results={}
        order=[0,1,2] if pair%2==0 else [2,1,0]
        for i in order:
            results[i]=sample(i%2)
        rows.append([pair,*results[0],*results[1],*results[2]])
    data="pair,rust_ns,rust_rss_bytes,k_ns,k_rss_bytes,control_ns,control_rss_bytes\n"
    data+="".join(",".join(map(str,row))+"\n" for row in rows)
    print(data)
    report=dict(workload="fractional tracks through LayoutJob with one-credit polls",pairs=len(rows),jobs_per_sample=2000)
    for name,i in [("k",3),("control",5)]:
        changes=sorted(100*(r[i]/r[1]-1) for r in rows)
        report[name+"_change_pct_p25_median_p75"]=[round(changes[j],2) for j in (2,5,8)]
    print(report)
    (work/"bench.csv").write_text(data)
    (work/"bench.json").write_text(json.dumps(report,indent=2)+"\n")
    print(work)
