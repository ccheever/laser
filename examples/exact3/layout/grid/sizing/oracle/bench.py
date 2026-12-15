from pathlib import Path
import json

def benchmark(run, harness, rust, dst, work):
    executables=[harness(tree,name,bench=True) for tree,name in [(rust,"stock"),(dst,"integrated")]]
    rss=work/"rss"
    def sample(index):
        time=run("time","-f","%M","-o",rss,executables[index])
        return int(time),int(rss.read_text())*1024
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
    Path("oracle/bench.csv").write_text(data)
    Path("oracle/bench.json").write_text(json.dumps(report,indent=2)+"\n")
