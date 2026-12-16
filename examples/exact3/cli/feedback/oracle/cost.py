"""Measure complete public calls on identical inputs including allocations."""
import os,sys,random,statistics,json

def measure(w,oracle,report,binary="cases"):
    data={k:report[k] for k in ('compiler','exact3','rustc','host')}
    rows=data['samples']=[]
    rng=random.Random(20261215)
    checksum=None
    before=os.getcwd()
    try:
        os.chdir(w)
        executable='ledger_cases' if binary=='append_cases' else binary
        extra=['append'] if binary=='append_cases' else []
        for i in range(15):
            row={}
            order=['rust','k','control']
            if i%2:order.reverse()
            for variant in order:
                with open('time.log','w') as out:
                    jobs=[(os.POSIX_SPAWN_DUP2,out.fileno(),1)]
                    pid=os.posix_spawn(w/executable,[executable,variant,*extra],os.environ,file_actions=jobs)
                    _,rc,usage=os.wait4(pid,0)
                    assert not rc
                with open('time.log') as log:
                    ns,digest=map(int,log.read().split())
                if checksum is None:checksum=digest
                assert digest==checksum
                row[variant]=dict(ns=ns,rss=usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024))
            rows.append(row)
    finally:
        os.chdir(before)
    counts={'cases':100*(report['comparisons']-20000),'surface_cases':1000,
            'identity_cases':7500,'append_cases':12,'audit_cases':6,
            'ledger_cases':20000,'action_cases':50000,'note_cases':5300,'policy_cases':5120,
            'config_cases':15000,'changed_cases':100,'lifecycle_cases':20,'wire_cases':16000,'staging_cases':400,'local_cases':2500,'collector_cases':50000,'submit_cases':2000,'transport_cases':5000,'sent_cases':500,'incoming_cases':5000,'settings_cases':5000}
    data['pairs_per_process']=counts[binary]
    med=statistics.median
    for variant in order:
        ratios=[100*(sample[variant]['ns']/sample['rust']['ns']-1) for sample in rows]
        draws=sorted(med(rng.choices(ratios,k=15)) for _ in range(10000))
        data[variant]=dict(ns=med(s[variant]['ns'] for s in rows)/data['pairs_per_process'],
                           rss=max(s[variant]['rss'] for s in rows),percent=med(ratios),low=draws[249],high=draws[9749])
        print(variant,data[variant])
    (oracle/('redact-cost.json' if binary=='cases' else binary.split('_')[0]+'-cost.json')).write_text(json.dumps(data,indent=2)+'\n')
