import json,os,random,statistics,sys
from pathlib import Path


def measure(work,oracle,report):
    rng=random.Random(20261215)
    median=statistics.median
    out={k:report[k] for k in ['compiler','exact3','rustc']}
    for verb in ['version','help','input','output','ops','explain']:
        samples=[]
        for i in range(15):
            order=['rust','adapter','control']
            if i%2: order.reverse()
            result={}
            for variant in order:
                argv=[str(work/'trial'),'rust' if variant=='control' else variant,verb]
                with (work/'timing').open('w') as f:
                    pid=os.posix_spawn(argv[0],argv,os.environ,file_actions=[(os.POSIX_SPAWN_DUP2,f.fileno(),1)])
                    _,rc,usage=os.wait4(pid,0)
                assert rc==0
                ns,count,size=map(int,(work/'timing').read_text().split())
                if not result and not samples: expected=count,size
                assert expected==(count,size)
                result[variant]=dict(ns=ns,rss_bytes=usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024))
            print(verb,json.dumps(result),flush=True)
            samples.append(result)
        stats=dict(calls=count)
        stats['top_level_keys' if verb in ('input','output') else 'text_bytes']=size
        for kind in ['rust','control','adapter']:
            changes=[100*(s[kind]['ns']/s['rust']['ns']-1) for s in samples]
            boot=sorted(median(rng.choices(changes,k=15)) for _ in range(10000))
            stats[kind]=dict(percent=median(changes),low=boot[249],high=boot[9749],
                ns=median(s[kind]['ns'] for s in samples),rss_bytes=max(s[kind]['rss_bytes'] for s in samples))
        print(verb,stats,flush=True)
        stats['samples']=samples
        out[verb]=stats
    (oracle/'bench.json').write_text(json.dumps(out,indent=2)+'\n')
