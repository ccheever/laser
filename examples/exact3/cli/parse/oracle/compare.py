import json,os,random,statistics,sys


def measure(run,oracle):
    work=run.work
    os.environ['XCLI_BUILD']=str(work)
    run.link('../parse/oracle/bench.rs','bench','-L','.','-lstatic=manual')
    samples=[]
    for i in range(15):
        order=['rust','prepared','project','control']
        if i%2: order.reverse()
        sample={}
        for kind in order:
            args=[str(work/'bench'),'rust' if kind=='control' else kind]
            with (work/'timing').open('w') as out:
                pid=os.posix_spawn(args[0],args,os.environ,file_actions=[(os.POSIX_SPAWN_DUP2,out.fileno(),1)])
                _,status,usage=os.wait4(pid,0)
            assert status==0
            ns,count,passed=map(int,(work/'timing').read_text().split())
            if not samples and not sample: expected=(count,passed)
            assert expected==(count,passed)
            sample[kind]=dict(ns=ns,rss_bytes=usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024))
        samples.append(sample)
        print(json.dumps(sample),flush=True)
    out=dict(workload='parse all stock grammar vectors with result construction and drop',calls=count,
             accepted=passed,compiler=run.report['compiler'],rustc=run.report['rustc'],samples=samples)
    rng=random.Random(20261215)
    median=statistics.median
    for kind in ['rust','control','prepared','project']:
        changes=[100*(s[kind]['ns']/s['rust']['ns']-1) for s in samples]
        boot=sorted(median(rng.choices(changes,k=len(samples))) for _ in range(10000))
        out[kind]=dict(percent=median(changes),low=boot[249],high=boot[9749],
                       ns=median(s[kind]['ns'] for s in samples),rss_bytes=max(s[kind]['rss_bytes'] for s in samples))
        print(kind,out[kind])
    (oracle/'bench.json').write_text(json.dumps(out,indent=2)+'\n')
