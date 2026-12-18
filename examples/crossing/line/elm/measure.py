"""Measure the selected archive and its pure K control on the same corpus."""
import csv
from pathlib import Path
import math
import random
import statistics as st
import subprocess
import sys

root=Path(sys.argv[1]) if len(sys.argv)>1 else Path('evidence')
root.mkdir(exist_ok=True)
dest=root/'paired.csv'
if not dest.exists():
    with dest.open('w',newline='') as f:
        out=csv.writer(f)
        out.writerow('pair,order,build,length,stop,mode,trial,count,elapsed_ns,checksum'.split(','))
        for i in range(24):
            order=['selected','portable','repeat']
            if i%2: order.reverse()
            if i%4>=2: order[0],order[1]=order[1],order[0]
            for j,kind in enumerate(order):
                path='portable/bench' if kind=='portable' else 'native/bench'
                lines=subprocess.check_output([path,'1','4'],text=True).splitlines()
                assert len(lines)==27
                for row in csv.reader(lines):
                    out.writerow([i,j,kind,*row])
                f.flush()
data={}
checks={}
with dest.open() as f:
    for r in csv.DictReader(f):
        key=(int(r['length']),int(r['stop']),int(r['mode']))
        assert checks.setdefault(key,r['checksum'])==r['checksum']
        data[key,r['build'],int(r['pair'])]=int(r['elapsed_ns'])/int(r['count'])
rng=random.Random(152)
def interval(v):
    reps=sorted(st.median(rng.choices(v,k=len(v))) for _ in range(2500))
    return [st.median(v),reps[62],reps[-63]]
def ratio(a,b):
    return [100*(x/y-1) for x,y in zip(a,b)]
def times(k,b):
    return [data[k,b,t] for t in range(24)]
with (root/'summary.csv').open('w',newline='') as f:
    out=csv.writer(f)
    out.writerow('n,stop,mode,ns,ns_lo,ns_hi,portable_ns,delta_pct,lo,hi,repeat_pct,repeat_lo,repeat_hi'.split(','))
    for key in sorted(checks):
        a,b,c=[times(key,m) for m in ('selected','portable','repeat')]
        n,k,m=key
        vals=interval(a)+[st.median(b)]+interval(ratio(a,b))+interval(ratio(a,c))
        out.writerow([n,['full','late','early'][k],['integrated','fits','second'][m],*[round(x,3) for x in vals]])
for mode in (0,1,2):
    keys=[k for k in checks if k[2]==mode]
    a,b,c=[[st.geometric_mean(data[k,m,t] for k in keys) for t in range(24)] for m in ('selected','portable','repeat')]
    print(mode,'selected vs portable %',interval(ratio(a,b)),'control %',interval(ratio(a,c)))
