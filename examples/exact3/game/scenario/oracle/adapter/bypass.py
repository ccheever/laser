"""Run each observed native entry with its call to K omitted, in isolation."""
from pathlib import Path
import re,subprocess

def require_entries(want,actual):
    missing=want-set(actual)
    if missing: raise AssertionError('missing K returns '+', '.join(sorted(missing)))

def sites(log):
    """Cargo's own --show-output sections identify a real driver for each entry."""
    for block in re.split(r'^ +Running ',log,flags=re.M)[1:]:
        header,_,data=block.partition('\n')
        if not header.endswith(')'): continue
        name,path=header[:-1].split(' (',1)
        for case,body in re.findall(r'^---- (\S+) stdout ----\n(.*?)(?=^---- |^successes:|^failures:|\Z)',data,re.M|re.S):
            # A test designed to catch *any* panic cannot distinguish an
            # adapter error from the debug capacity fault it is injecting.
            if case=='seeded_unchecked_rollback_capacity_is_refused': continue
            calls=set(re.findall(r'^SC_CALL (sc_\w+)$',body,re.M))
            for symbol in calls: yield symbol,(len(calls),case,path,name)

def rejected(binary,args,cwd,env,name):
    p=subprocess.run([binary,*args],env=dict(env,SC_SKIP_K=name),cwd=cwd,
                     capture_output=True,text=True,timeout=60)
    # A compile failure, startup error, timeout, or unrelated failed case is
    # never counted. The seed must be entered and its error reach the caller.
    out=p.stdout+p.stderr
    assert p.returncode!=0 and 'SC_BYPASS '+name in out and 'Fail(9709)' in out,(name,out[-1500:])
    assert 'SC_CALL '+name+'\n' not in out,name

def check(s,dest,env,ev,bindings):
    drivers={}
    for suite in bindings:
        for name,site in sites((s/(suite+'.log')).read_text()):
            drivers[name]=min(drivers.get(name,site),site)
    required=set(Path('oracle/adapter/required.txt').read_text().split())
    require_entries(required,drivers)
    assert set(drivers)==set().union(*bindings.values())
    # The stock crate is a working Rust fallback that produces the correct
    # answers. Apply the very same return gate to those passing tests.
    stock=(s/'stock-tests.log').read_text()
    assert 'test result: ok.' in stock
    try: require_entries(required,re.findall(r'^SC_CALL (sc_\w+)$',stock,re.M))
    except AssertionError as error: assert 'missing K returns' in str(error)
    else: raise AssertionError('stock-only fallback passed the integrated gate')
    evidence={}
    for name,(_,case,binary,group) in sorted(drivers.items()):
        rejected(binary,['--exact',case,'--nocapture'],dest,env,name)
        evidence[name]=[group,case]
    ev['skip_k']=dict(stock_fallback_rejected=True,tests=evidence)
    print('Refused Rust-only fallback and',len(evidence),'individual native bypasses',flush=True)
