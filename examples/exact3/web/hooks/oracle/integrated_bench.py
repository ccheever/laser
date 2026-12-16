"""Paired process costs of one unmodified publishing and delivery test."""
import hashlib,json,os,re,shutil,statistics,subprocess,sys,time
from pathlib import Path
from suites import runtime,tree,work

def binary(label):
    log=(work/(label+'-submit.log')).read_text()
    assert 'test result: ok. 1 passed;' in log
    return Path(re.search(r'Running tests/root-submit.rs \((.+)\)',log)[1])

def preserve():
    shutil.copy2(binary('stock'),work/'baseline-submit')

def measure():
    env=runtime()
    env.pop('HOOK_CALLS',None)
    runner=next(v for k,v in env.items() if k.startswith('CARGO_TARGET_') and k.endswith('_RUNNER'))
    test='submit_uses_a_native_form_and_keeps_input_delivery'
    programs={'stock':work/'baseline-submit','adapter':binary('adapter')}
    hashes={name:hashlib.sha256(p.read_bytes()).hexdigest() for name,p in programs.items()}
    assert len(set(hashes.values()))==len(programs)
    def sample(name):
        log=work/('bench-'+name+'.log')
        with log.open('wb') as output:
            start=time.perf_counter_ns()
            with subprocess.Popen([runner,programs[name],'--exact',test],cwd=tree,env=env,
                                  stdout=output,stderr=subprocess.STDOUT) as proc:
                _,status,usage=os.wait4(proc.pid,0)
                proc.returncode=os.waitstatus_to_exitcode(status)
                elapsed=time.perf_counter_ns()-start
        assert not proc.returncode and 'test result: ok. 1 passed;' in log.read_text(),log
        return dict(wall_ns=elapsed,peak_rss_bytes=usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024))
    warmup={name:sample(name) for name in programs}
    pairs=[]
    for i in range(6):
        order=list(programs)
        if i%2: order.reverse()
        pairs.append({name:sample(name) for name in order})
    def paired(metric):
        ratios=[row['adapter'][metric]/row['stock'][metric] for row in pairs]
        return dict(min=min(ratios),median=statistics.median(ratios),max=max(ratios))
    result=dict(test=test,profile='Cargo test with release K',binaries=hashes,warmup=warmup,pairs=pairs,
                elapsed_ratio=paired('wall_ns'),rss_ratio=paired('peak_rss_bytes'))
    (work/'integrated-bench.json').write_text(json.dumps(result,indent=2))
    print('Root submission ratios',result['elapsed_ratio'],result['rss_ratio'],flush=True)
