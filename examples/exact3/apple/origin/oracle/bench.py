from pathlib import Path
import json, re

def measure(tree, work, run):
    clock=(tree/'apple/origin/src/clock.rs').read_text()
    limit=(tree/'engine/origin-state/src/time.rs').read_text()
    original=re.search('fn boot_clock.*?\n}',clock,re.S).group()
    (work/'bench.rs').write_text(re.search('pub const MAX_CLOCK_MS:.*',limit).group()+
        '\n'+original+'\n'+Path('oracle/bench.rs').read_text())
    run(['rustc','--edition=2021','-O','bench.rs','-L','.','-lstatic=ao','-o','bench'])
    raw=run([work/'bench'])
    print(raw)
    pairs=[list(map(int,line.split())) for line in raw.splitlines()]
    assert len(pairs)==21
    def interval(i):
        d=sorted((p[i]/p[0]-1)*100 for p in pairs)
        return [round(d[j],2) for j in (5,10,15)]
    result={'workload':'valid boot x500000','ns_rust_k_control':pairs,
        'paired_pct_lower_median_upper':interval(1),'control_pct':interval(2),
        'archive_bytes':(work/'libao.a').stat().st_size,
        'heap_allocations_valid_path':0,'input_bytes':16,'output_bytes':8}
    print(result)
    Path('bench.json').write_text(json.dumps(result,indent=2)+'\n')

def integrated(tree,work,overlay):
    import platform,subprocess,time,statistics
    for label,adapt in [('stock',False),('mixed',True)]:
        exe=overlay(tree,[],{},adapt,optimized=True)
        exe.replace(work/label)
    name='presentation::timer_tests::a_timer_origin_session_arms_its_deadline_and_fires_its_wake_on_the_host_clock'
    def sample(label):
        darwin=platform.system()=='Darwin'
        flag=['-l'] if darwin else ['-f','%M']
        start=time.perf_counter_ns()
        p=subprocess.run(['/usr/bin/time',*flag,work/label,'--exact',name],
                         cwd=tree,text=True,capture_output=True)
        elapsed=time.perf_counter_ns()-start
        if p.returncode or '1 passed' not in p.stdout: raise RuntimeError(p.stdout+p.stderr)
        rss=int(re.search(r'(\d+)\s+maximum resident set size',p.stderr).group(1)) if darwin else int(p.stderr.strip().splitlines()[-1])*1024
        return [elapsed,rss]
    pairs=[]
    for i in range(10):
        if i%2:
            k=sample('mixed')
            r=sample('stock')
        else:
            r=sample('stock')
            k=sample('mixed')
        control=sample('stock')
        if i:
            pairs.append([r,k,control])
            print(pairs[-1],flush=True)
    def interval(j):
        x=sorted((row[j][0]/row[0][0]-1)*100 for row in pairs)
        return [round(x[i],2) for i in [1,4,7]]
    data={'workload':name,'order':'stock mixed control, each [ns, RSS bytes]',
          'pairs':pairs,'paired_pct_lower_median_upper':interval(1),'control_pct':interval(2),
          'median_rss':[statistics.median(row[j][1] for row in pairs) for j in [0,1,2]]}
    print(data['paired_pct_lower_median_upper'],data['median_rss'])
    Path('integrated.json').write_text(json.dumps(data,indent=2)+'\n')
