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
    stock_cases={}
    for control in [stock,(s/'stock-playtest.log').read_text()]:
        for block in re.split(r'^ +Running ',control,flags=re.M)[1:]:
            group=block.split(' (',1)[0]
            for case in re.findall(r'^test (\S+) \.\.\. ok$',block,re.M):
                stock_cases[group,case]=block
    evidence={}
    for name,(_,case,binary,group) in sorted(drivers.items()):
        original=stock_cases[group,case]
        try: require_entries({name},re.findall(r'^SC_CALL (sc_\w+)$',original,re.M))
        except AssertionError as error: assert str(error)=='missing K returns '+name
        else: raise AssertionError(('unmodified Rust answer passed the return gate',name))
        rejected(binary,['--exact',case,'--nocapture'],dest,env,name)
        discard(binary,['--exact',case,'--nocapture'],dest,env,name)
        evidence[name]=[group,case]
    ev['skip_k']=dict(stock_fallback_rejected=True,tests=evidence)
    print('Refused Rust-only fallback and',len(evidence),'individual native bypasses',flush=True)

def discard(binary,args,cwd,env,name):
    """A passing driver remains correct when only this scalar comes from a Rust replay."""
    import tempfile
    with tempfile.TemporaryDirectory() as tmp:
        trace=Path(tmp)/'calls'
        values=Path(tmp)/'answers'
        def execute(mode):
            trace.unlink(missing_ok=True)
            p=subprocess.run([binary,*args],env=dict(env,SC_REPLACE=name,SC_VALUES=str(values),
                SC_CLI_TRACE=str(trace),**mode),cwd=cwd,capture_output=True,text=True,timeout=90)
            text=p.stdout+p.stderr
            assert p.returncode in ([0] if '--exact' in args else [0,2]),(name,text[-1300:])
            calls=set(re.findall(r'^SC_CALL (sc_\w+)$',text,re.M))
            if trace.exists(): calls.update(trace.read_text().splitlines())
            return p,calls
        before,actual=execute({})
        assert values.stat().st_size and name in actual,name
        after,seen=execute({'SC_PLAY':'1'})
        assert 'SC_DISCARD '+name in after.stderr+after.stdout,name
        assert before.returncode==after.returncode
        if '--exact' in args:
            assert '1 passed' in after.stdout,(name,after.stdout[-300:])
        else:
            assert before.stdout==after.stdout and before.stderr==after.stderr.replace('SC_DISCARD '+name+'\n',''),name
        try: require_entries({name},seen)
        except AssertionError as e: assert str(e)=='missing K returns '+name
        else: raise AssertionError('discarded answer accepted for '+name)

def inventory(dest,ev):
    import hashlib,json
    from pathlib import Path
    rows={str(p.relative_to(dest)):p.read_bytes() for p in sorted((dest/'src').rglob('*.rs'))}
    # A caller that records a successful return and then ignores it can
    # preserve every public result. Also enforce the reviewed call sites.
    reviewed=json.loads(Path('oracle/adapter/projection.json').read_text())
    def verify(files):
        actual={f:hashlib.sha256(b).hexdigest() for f,b in files.items()}
        assert actual==reviewed,'unreviewed Rust implementation or return path'
    verify(rows)
    entries={n.decode():p for p,b in rows.items() for n in re.findall(rb'scenario_k::(sc_\w+)\(',b)}
    records=ev['skip_k']
    drivers=set(records['tests'])|set(records['cli'])|set(records['feedback'])
    assert set(entries)==drivers,(set(entries)-drivers,drivers-set(entries))
    records['native_entries']=sorted(entries)
    records['native_discards_refused']=len(entries)
    print('Refused skip and post-call scalar substitution for',len(entries),'native bindings',flush=True)
