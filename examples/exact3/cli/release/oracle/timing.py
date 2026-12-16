"""Measure replay paths using all permutations of Rust/K/Rust triples."""
import itertools,json,os,random,statistics,sys

def measure(w,oracle,report,tasks=('argv','claims'),output='verify-timing.json'):
    previous=os.getcwd()
    os.chdir(w)
    rng=random.Random(20261215)
    median=statistics.median
    results={k:report[k] for k in ('compiler','exact3','rustc','host')}
    for task in tasks:
        repeat={'stderr':2080,'android':3072,'sign':4096,'step':13056,'argv':11648,'claims':1680,'flags':4096,'provider':9216,'revision':4352,'route':10752,'answer':4352,'setup':4096,'profile':1472,'receipts':1664,'signing':256,'resolve':2880,'symbolicate':576,'inventory':2304,'walk':48,'host':4096,'webplan':448,'build':3808}[task]
        samples=[]
        positions=list(itertools.permutations(('rust','adapter','control')))
        for i in range(18):
            sample={}
            order=positions[i%len(positions)]
            for variant in order:
                suite='verify' if task in ('argv','claims') else 'update' if task in ('flags','provider') else 'why'
                program=str(w/(('k' if variant=='adapter' else 'stock')+suite))
                args=[program,task]
                if task in ('signing','setup'):
                    program=str(w/'setup_cases')
                    args=[program,task,variant]
                if task in ('webplan','build'):
                    program=str(w/'build_cases')
                    args=[program,task,variant]
                if task in ('android','stderr'):
                    program=str(w/(task+'_cases'))
                    args=[program,variant]
                if task=='sign':
                    program=str(w/'sign_cases')
                    args=[program,variant]
                if task=='step':
                    program=str(w/'step_cases')
                    args=[program,variant]
                if task=='host':
                    program=str(w/'host_cases')
                    args=[program,variant]
                if task in ('profile','receipts'):
                    program=str(w/'push_cases')
                    args=[program,task,variant]
                if task in ('resolve','symbolicate'):
                    program=str(w/'symbol_cases')
                    args=[program,task,variant]
                if task in ('inventory','walk'):
                    program=str(w/'migration_cases')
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
