"""@ref LLP 0046.045.004#revision-after-panel-review — size versus dispatch."""
from pathlib import Path
import random
import statistics as stats
import sys
import csv
import itertools

from placement import BASE, common

sys.path.insert(0,str(BASE/'programs'))
from measure import link,run,setup,LISTINGS

if not __debug__:
    raise RuntimeError('Run with assertions enabled')


def bench(w,laser,render,path):
    w.mkdir()
    shared=w/'common'
    source=(BASE/'stereo/stages.lsrm').read_text()
    shared.with_suffix('.lsrm').write_text(common(source))
    jobs=[]
    for name,entry in [('stages',LISTINGS[0]),
          ('shared',('stereo',str(shared),'shape',
                     '5000d7652ce490aa1f984e9a8c4fccba88a52d7a2e631a94bd5fd62aae129c92'))]:
        setup(w/name,laser,render,*entry)
        for order in ('first','last'):
            binary=link(w/name,True,order,0,80)
            jobs.extend((name,order,binary,p) for p in range(5))
    random.Random(4645).shuffle(jobs)
    with path.open('w') as out:
        writer=csv.writer(out,lineterminator='\n')
        writer.writerow('name order process mode n batch arm first reps k rust'.split())
        for name,order,binary,p in jobs:
            lines=run(binary,str(137+p)).splitlines()
            assert len(lines)==26*8*6
            for line in lines:
                mode,n,batch,arm,*rest=line.split(',')
                if arm in ('neon','safe','repeat') and int(n) in (16,257,480,1024):
                    writer.writerow([name,order,p,mode,n,batch,arm,*rest])


def show(path):
    with path.open() as f:
        rows=list(csv.DictReader(f))
    for n,mode,arm in itertools.product(('16','257','480','1024'),('side','center'),('safe','neon','repeat')):
        out=[n,mode,arm]
        for name,order in itertools.product(('stages','shared'),('first','last')):
            pairs=[r for r in rows if [r[k] for k in ['name','order','mode','n','arm']]==[name,order,mode,n,arm]]
            assert len(pairs)==30
            ratios=[]
            for p in range(5):
                group=[r for r in pairs if int(r['process'])==p]
                assert [int(r['batch']) for r in group]==list(range(6))
                ratios.append(stats.median(int(r['k'])/int(r['rust']) for r in group))
            out.append(f'{stats.median(ratios):.3f} [{min(ratios):.3f},{max(ratios):.3f}]')
        print(*out)


if __name__=='__main__':
    path=Path(sys.argv[-1])
    if len(sys.argv)==5:
        bench(*(Path(p).resolve() for p in sys.argv[1:4]),path)
    show(path)
