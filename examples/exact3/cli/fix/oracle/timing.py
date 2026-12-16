"""Time the actual typed projections on the model test's two orderings."""
import json,os,random,statistics,sys

def measure(w,oracle,report,tasks=('rows','envelope','rename','rehearse','schedule','apply','dry','limit','bad-input','invalid-record','duplicate','handler'),output='bench.json'):
    previous=os.getcwd()
    os.chdir(w)
    rng=random.Random(20261215)
    median=statistics.median
    results={k:report[k] for k in ('compiler','exact3','rustc','host')}
    for task in tasks:
        files=task in ('rename','rehearse')
        drive=task in ('schedule','apply','dry')
        repeat={'handler':4,'bad-input':32,'duplicate':4,'invalid-record':32,'limit':2}.get(task)
        samples=[]
        for i in range(15):
            sample={}
            order=['rust','adapter','control']
            if i%2: order.reverse()
            for variant in order:
                program=str(w/('typed' if variant=='adapter' else 'harvest'))
                if files:program=str(w/('kfiles' if variant=='adapter' else 'stockfiles'))
                if drive:program=str(w/('kdrive' if variant=='adapter' else 'stockdrive'))
                if repeat:program=str(w/('kinput' if variant=='adapter' else 'stockinput'))
                with (w/'time').open('w') as f:
                    child=os.posix_spawn(program,[program,task],os.environ,
                        file_actions=[(os.POSIX_SPAWN_DUP2,f.fileno(),1)])
                    _,rc,usage=os.wait4(child,0)
                assert rc==0
                ns,count=map(int,(w/'time').read_text().split())
                assert count==(repeat if repeat else 16 if files else 48 if task=='schedule' else 4 if drive else 4007)
                sample[variant]=dict(ns=ns,rss_bytes=usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024))
            samples.append(sample)
            print(task,json.dumps(sample),flush=True)
        results[task]=dict(samples=samples)
        results[task]['invocations' if repeat else 'files' if files else 'forests' if drive else 'lists']=count
        for variant in order:
            ratios=[100*(s[variant]['ns']/s['rust']['ns']-1) for s in samples]
            boot=sorted(median(rng.choices(ratios,k=len(samples))) for _ in range(10000))
            results[task][variant]=dict(ns=median(s[variant]['ns'] for s in samples),
                rss_bytes=max(s[variant]['rss_bytes'] for s in samples),
                percent=median(ratios),low=boot[249],high=boot[9749])
    os.chdir(previous)
    (oracle/output).write_text(json.dumps(results,indent=2)+'\n')
