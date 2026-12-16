"""Fresh processes, alternating controls and paired intervals including host costs."""
import os, time, sys, random, statistics, json

def measure(w,oracle,report):
    data={k:report[k] for k in ('compiler','exact3','rustc','host')}
    randomizer=random.Random(20261215)
    for task in ['session','tool','web']:
        item=data[task]=dict(samples=[],calls=5000 if task=='web' else 1)
        for i in range(15):
            order=['stock','adapter','control']
            if i%2:order.reverse()
            sample={}
            for variant in order:
                binary='adapter' if variant=='adapter' else 'stock'
                env=dict(os.environ,ANSWER='new',EXACT_AGENT_MCP=str(w/'stock'))
                if task=='web':
                    exe=w/'web_cases'
                    argv=[str(exe),'rust' if binary=='stock' else 'adapter']
                else:
                    exe=w/'driver'
                    os.link(w/binary,exe)
                    argv=[str(exe)]+(['--session','app','dir'] if task=='session' else ['dev-preflight'])
                try:
                    with (w/'cost').open('w') as log,(w/'trace').open('w') as trace:
                        files=[(os.POSIX_SPAWN_DUP2,log.fileno(),1),(os.POSIX_SPAWN_DUP2,trace.fileno(),2)]
                        start=time.perf_counter_ns()
                        pid=os.posix_spawn(exe,argv,env,file_actions=files)
                        _,rc,usage=os.wait4(pid,0)
                        ns=time.perf_counter_ns()-start
                    assert os.waitstatus_to_exitcode(rc)==(37 if task=='tool' else 0)
                    if task=='web':ns=int((w/'cost').read_text())
                    else:
                        output=((w/'cost').read_bytes(),(w/'trace').read_bytes())
                        if not sample:reference=output
                        assert output==reference
                    sample[variant]=dict(ns=ns,rss=usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024))
                finally:
                    if task!='web':exe.unlink()
            item['samples'].append(sample)
        med=statistics.median
        for variant in order:
            samples=item['samples']
            ratios=[100*(s[variant]['ns']/s['stock']['ns']-1) for s in samples]
            draws=sorted(med(randomizer.choices(ratios,k=15)) for _ in range(10000))
            item[variant]=dict(ns=med(s[variant]['ns'] for s in samples)/item['calls'],
                              rss=max(s[variant]['rss'] for s in samples),percent=med(ratios),low=draws[249],high=draws[9749])
            print(task,variant,item[variant],flush=True)
    (oracle/'launch-timing.json').write_text(json.dumps(data,indent=2)+'\n')

def startup(w,oracle,report):
    data={k:report[k] for k in ('compiler','exact3','rustc','host')}
    randomizer=random.Random(20261215)
    samples=data['samples']=[]
    env=dict(os.environ,EXACT_TOOLCHAIN_ROOT='test-root',CHROME='./browser')
    for key in ('BAD_INSTALL','ERROR'):
        env.pop(key,None)
    previous=os.getcwd()
    try:
        os.chdir(w/'app')
        for i in range(15):
            order=['original','replacement','control']
            if i%2:order.reverse()
            row={}
            for variant in order:
                path=w/('original' if variant=='control' else variant)
                with (w/'receipt').open('w') as log:
                    start=time.perf_counter_ns()
                    pid=os.posix_spawn(path,[str(path),'open','web','/'],env,file_actions=[(os.POSIX_SPAWN_DUP2,log.fileno(),1)])
                    _,rc,usage=os.wait4(pid,0)
                    ns=time.perf_counter_ns()-start
                assert rc==0
                receipt=(w/'receipt').read_bytes()
                assert b'install Browser' in receipt
                if not row:expected=receipt
                assert receipt==expected
                row[variant]=dict(ns=ns,rss=usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024))
            samples.append(row)
    finally:
        os.chdir(previous)
    med=statistics.median
    for name in order:
        ratios=[100*(s[name]['ns']/s['original']['ns']-1) for s in samples]
        draws=sorted(med(randomizer.choices(ratios,k=15)) for _ in range(10000))
        data[name]=dict(ns=med(s[name]['ns'] for s in samples),rss=max(s[name]['rss'] for s in samples),
                        percent=med(ratios),low=draws[249],high=draws[9749])
        print(name,data[name],flush=True)
    (oracle/'entry-timing.json').write_text(json.dumps(data,indent=2)+'\n')
