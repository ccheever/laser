"""Measure formatter, editor and module commands in alternating Rust/K/Rust triples."""
import itertools,json,os,random,statistics,sys

def measure(w,oracle,report,tasks=('check','write','stdin','buffers','invalid','locations'),output='editor-timing.json'):
    previous=os.getcwd()
    os.chdir(w)
    rng=random.Random(20261215)
    median=statistics.median
    results={k:report[k] for k in ('compiler','exact3','rustc','host')}
    for task in tasks:
        repeat={'preview':9216,'native':9216,'small':24576,'spread':24576,'repeat':24576,'check':128,'write':8,'stdin':64,'buffers':32,'invalid':32,'locations':128,'create':8,'inspect':8,'one':128,'many':128,'paths':8192,'lookup':256}[task]
        samples=[]
        maps=task in ('small','spread','repeat')
        guide=task in ('preview','native')
        rotate=maps or guide or task in ('one','many','paths','lookup')
        positions=list(itertools.permutations(('rust','adapter','control')))
        for i in range(18 if rotate else 15):
            sample={}
            order=['rust','adapter','control']
            if i%2: order.reverse()
            if rotate: order=positions[i%len(positions)]
            for variant in order:
                suite='paths' if task in ('paths','lookup') else 'reports' if rotate else 'module' if task in ('create','inspect') else 'fmt' if task in ('check','write') else 'sites' if task=='locations' else 'stream'
                program=str(w/(('k' if variant=='adapter' else 'stock')+suite))
                args=[program,task]
                if maps or guide:
                    program=str(w/('site_map_cases' if maps else 'guidance_cases'))
                    args=[program,task,variant]
                with (w/'time').open('w') as f:
                    child=os.posix_spawn(program,args,os.environ,
                        file_actions=[(os.POSIX_SPAWN_DUP2,f.fileno(),1)])
                    _,rc,usage=os.wait4(child,0)
                assert rc==0
                ns,count=map(int,(w/'time').read_text().split())
                assert count==repeat
                sample[variant]=dict(ns=ns,rss_bytes=usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024))
            samples.append(sample)
            print(task,json.dumps(sample),flush=True)
        results[task]=dict(samples=samples)
        results[task]['invocations']=count
        for variant in order:
            ratios=[100*(s[variant]['ns']/s['rust']['ns']-1) for s in samples]
            boot=sorted(median(rng.choices(ratios,k=len(samples))) for _ in range(10000))
            results[task][variant]=dict(ns=median(s[variant]['ns'] for s in samples),
                rss_bytes=max(s[variant]['rss_bytes'] for s in samples),
                percent=median(ratios),low=boot[249],high=boot[9749])
    os.chdir(previous)
    (oracle/output).write_text(json.dumps(results,indent=2)+'\n')
