"""Use the original Rust binary twice per triple to measure noise.
The timed loop starts after plan compilation. RSS includes compilation.
"""
import itertools
import json
import os
import random
import statistics
import sys


def measure(work,oracle,report):
    previous=os.getcwd()
    rng=random.Random(20261215)
    results={k:report[k] for k in ('compiler','exact3','rustc','host')}
    orders=list(itertools.permutations(('rust','adapter','control')))
    median=statistics.median
    try:
        os.chdir(work)
        for task in ('bindings','svg','commands','locale','modules'):
            samples=[]
            count=None
            for order in orders*3:
                sample={}
                for variant in order:
                    program=str(work/('kcontext' if variant=='adapter' else 'stockcontext'))
                    with (work/'time-context').open('w') as f:
                        pid=os.posix_spawn(program,[program],dict(os.environ,XCLI_TIMING=task),
                            file_actions=[(os.POSIX_SPAWN_DUP2,f.fileno(),1)])
                        _,status,usage=os.wait4(pid,0)
                    assert status==0,(task,variant,status)
                    ns,total=map(int,(work/'time-context').read_text().split())
                    assert total>0 and (count is None or count==total)
                    count=total
                    sample[variant]=dict(ns=ns,rss_bytes=usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024))
                print(task,sample,flush=True)
                samples.append(sample)
            study=dict(samples=samples,invocations=512,locations=count)
            for variant in orders[0]:
                values=[100*(s[variant]['ns']/s['rust']['ns']-1) for s in samples]
                boot=sorted(median(rng.choices(values,k=len(values))) for _ in range(10000))
                study[variant]=dict(ns=median(s[variant]['ns'] for s in samples),
                    rss_bytes=max(s[variant]['rss_bytes'] for s in samples),percent=median(values),
                    low=boot[249],high=boot[9749])
            results[task]=study
            (oracle/'context-timing.json').write_text(json.dumps(results,indent=2)+'\n')
    finally:
        os.chdir(previous)
