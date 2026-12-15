import json, os, subprocess, sys, tempfile

def benchmark(run, harness, rust, dst, work):
    executables=[harness(tree,name,bench=True) for tree,name in [(rust,"stock"),(dst,"integrated")]]
    def sample(index):
        with tempfile.TemporaryFile(dir=work) as out:
            p=subprocess.Popen([executables[index]], stdout=out)
            _,status,usage=os.wait4(p.pid,0)
            p.returncode=os.waitstatus_to_exitcode(status)
            if p.returncode:
                raise subprocess.CalledProcessError(p.returncode,p.args)
            out.seek(0)
            return int(out.read()),usage.ru_maxrss*(1 if sys.platform=="darwin" else 1024)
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
