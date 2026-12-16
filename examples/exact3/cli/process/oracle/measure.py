"""Time the envelope API including the adapter. Alternate the two Rust controls."""
import random,json,os,statistics,sys

def measure(w,oracle,report,tasks=('terminal','diagnostics','finding','records','json','emit','dispatch','arguments')):
    results={k:report[k] for k in ('host','compiler','rustc','exact3')}
    rng=random.Random(20261215)
    for name in tasks:
        count=2400 if name in ('records','arguments') else 24
        task=results[name]={'samples':[],'calls':count}
        for i in range(15):
            row={}
            variants=['rust','adapter','control']
            if i%2:variants.reverse()
            for key in variants:
                arg=('adapter' if key=='adapter' else 'rust')+'-'+name
                program=str(w/(name if name in ('records','arguments') else 'cases'))
                with (w/'cost').open('w') as f:
                    pid=os.posix_spawn(program,[program,arg],os.environ,file_actions=[(os.POSIX_SPAWN_DUP2,f.fileno(),1)])
                    _,rc,usage=os.wait4(pid,0)
                assert rc==0
                ns,count=map(int,(w/'cost').read_text().split())
                assert count==task['calls']
                row[key]=dict(ns=ns,rss_bytes=usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024))
            task['samples'].append(row)
        med=statistics.median
        for key in variants:
            samples=task['samples']
            ratios=[100*(s[key]['ns']/s['rust']['ns']-1) for s in samples]
            boot=sorted(med(rng.choices(ratios,k=len(ratios))) for _ in range(10000))
            task[key]=dict(ns=med(s[key]['ns'] for s in samples),rss_bytes=max(s[key]['rss_bytes'] for s in samples),
                           percent=med(ratios),low=boot[249],high=boot[9749])
            print(name,key,task[key],flush=True)
    for name in tasks:
        data={k:results[k] for k in ('host','compiler','rustc','exact3',name)}
        (oracle/(name+'-timing.json')).write_text(json.dumps(data,indent=2)+'\n')
