"""Summarise the paired raw release samples without averaging ratios across workloads."""
import csv
from pathlib import Path
from statistics import median

root=Path(__file__).parent

def timings():
    samples={}
    for file in ("bench","paired"):
        with (root/(file+".csv")).open() as data:
            for row in csv.DictReader(data):
                name=row.get("workload","templates")
                values=samples.setdefault(name,[])
                assert int(row.get("pair",row.get("round")))==len(values)
                count=int(row.get("calls",100000))
                assert count>0
                values.append((count,int(row["rust_ns"])/count,
                               int(row.get("mixed_ns",row.get("k_ns")))/count,
                               int(row["control_rust_ns"])/count,
                               *[int(row[col])/1024 if row.get(col) else None
                                 for col in ["rust_rss_bytes","mixed_rss_bytes"]]))
    for name,rows in samples.items():
        assert len(rows)==17
        calls,r,k,c,rmem,kmem=zip(*rows)
        assert len(set(calls))==1
        change=sorted((a/b-1)*100 for a,b in zip(k,r))
        control=sorted((a/b-1)*100 for a,b in zip(c,r))
        rss="same process" if name=="templates" else "unavailable"
        if all(rmem) and all(kmem):
            rss=f"{median(rmem):,.0f} / {median(kmem):,.0f}"
        yield name,calls[0],median(r),median(k),change,control,rss


if __name__=="__main__":
    for name,n,r,k,q,c,rss in timings():
        print(f"| {name} | {n:,} | {r:,.2f} | {k:,.2f} | {q[8]:+.1f}% "
              f"({q[4]:+.1f} to {q[12]:+.1f}) | {c[8]:+.1f}% | {rss} |")
