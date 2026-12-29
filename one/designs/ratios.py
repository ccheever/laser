import csv, sys, math, statistics as st, random
from collections import defaultdict
random.seed(1)
t=defaultdict(dict)
for k in (1,2):
    for r in csv.DictReader(open(f"{sys.path[0]}/time{k}.csv")): t[r["program"],r["side"]][k,r["round"]]=int(r["cpu_ns"])/int(r["reps"])
progs=list(dict.fromkeys(p for p,_ in t)); sides=["again","neon","opus","rust"]
print("program  ns/call "+" ".join(f"{x:>7}" for x in sides))
R={}
for p in progs:
    a=t[p,"today"]; R[p]={s:[t[p,s][k]/a[k] for k in a] for s in sides}
    print(f"{p:8}{st.median(a.values()):9.0f} "+" ".join(f"{st.median(R[p][s]):7.3f}" for s in sides))
def geo(s,pick): return math.exp(sum(math.log(st.median(pick(R[p][s]))) for p in progs)/len(progs))
for s in sides:
    b=sorted(geo(s,lambda x: random.choices(x,k=len(x))) for _ in range(500)); print(s, round(geo(s,lambda x:x),3), [round(b[12],3),round(b[487],3)])
