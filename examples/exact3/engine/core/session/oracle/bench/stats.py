import sys, statistics as st, random
from pathlib import Path
def load(p):
    d={}
    for line in Path(p).read_text().split("\n"):
        f=line.split()
        if f and f[0]=="round":
            for k in range(2,len(f),2): d.setdefault(f[k],[]).append(int(f[k+1])/1e6)
    return d
root=Path(sys.argv[1])
ws=None
for i in range(1,5):
    s=load(root/f"stock-{i}.txt"); k=load(root/f"k-{i}.txt"); ws=list(s)
    print(f"run {i}: "+"  ".join(f"{w} {st.median(s[w]):.1f}/{st.median(k[w]):.1f}" for w in ws))
random.seed(1)
for w in ws:
    S=[x for i in range(1,5) for x in load(root/f"stock-{i}.txt")[w]]
    K=[x for i in range(1,5) for x in load(root/f"k-{i}.txt")[w]]
    r=st.median(K)/st.median(S)
    boots=sorted(st.median(random.choices(K,k=len(K)))/st.median(random.choices(S,k=len(S))) for _ in range(2000))
    print(f"{w}: stock median {st.median(S):.1f} ms min {min(S):.1f}; K median {st.median(K):.1f} min {min(K):.1f}; K/stock {r:.3f} 95% [{boots[50]:.3f}, {boots[1949]:.3f}]")
