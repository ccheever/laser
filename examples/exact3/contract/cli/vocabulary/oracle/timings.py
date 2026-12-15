"""Report the paired K/Rust ratio and a descriptive bootstrap interval."""
import re,random,statistics
from pathlib import Path

def summarize(samples):
    for name in ['','card ','lookup ','catalog ']:
        pairs={}
        for index,arm,time in re.findall('^'+name+r'pair=(\d+) k=(true|false) ns=(\d+)',samples,re.M):
            pairs.setdefault(index,{})[arm]=int(time)
        ratios=[v['true']/v['false'] for v in pairs.values()]
        rng=random.Random(1014)
        bootstrap=sorted(statistics.median(rng.choices(ratios,k=len(ratios))) for _ in range(20000))
        print(name.strip() or 'frames',len(pairs),
              *(int(statistics.median(v[k] for v in pairs.values())) for k in ('false','true')),
              *(round(x,3) for x in (min(ratios),statistics.median(ratios),max(ratios),bootstrap[499],bootstrap[19499])))

if __name__=='__main__':
    summarize(''.join(Path(__file__).with_name(name+'-bench.txt').read_text() for name in ('frames','commands')))
