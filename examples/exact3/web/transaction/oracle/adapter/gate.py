"""Compare the same Cargo targets, test totals and exact failing test locations."""
import hashlib, json, re

def report(cmd,code,msg):
    targets=[]
    failures=[]
    sites=[]
    incomplete=[]
    parts=re.split(r'(?m)^ +(?:Running ([^\n]+\.rs) \([^\n]+\)|Doc-tests (\S+))$',msg)
    cargo=[parts[0]]
    for unit,doc,part in zip(parts[1::3],parts[2::3],parts[3::3]):
        name=unit or 'doc '+doc
        rows=re.findall(r'(?m)^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured; (\d+) filtered out',part)
        if not rows:
            incomplete.append(name)
            continue
        # Child processes print their own "error:" lines before the harness
        # result. Only the outer Cargo diagnostics follow the last summary.
        cargo.append(part.rsplit('test result:',1)[-1])
        passed,failed,ignored,measured,filtered=map(int,rows[-1])
        targets.append((name,passed,failed,ignored,measured,filtered))
        for test in re.findall(r'(?m)^test (\S+) \.\.\. FAILED$',part):
            failures.append((name,test))
        for test,site in re.findall(r"(?m)^thread '([^']+)' (?:\(\d+\) )?panicked at ([^\n]+)",part):
            sites.append((name,test,site))
    inventory=sorted((n,p+f,i,m,x) for n,p,f,i,m,x in targets)
    result=dict(command=' '.join(cmd),code=code,suites=len(targets),
                passed=sum(t[1] for t in targets),failed=sum(t[2] for t in targets),
                ignored=sum(t[3] for t in targets),
                inventory=hashlib.sha256(json.dumps(inventory).encode()).hexdigest())
    if incomplete:result['incomplete']=incomplete
    if code or failures:
        result['failures']=sorted(t for _,t in failures)
        result['failure_sites']=sorted(' | '.join(site) for site in sites)
    errors=re.findall(r'^error: (.*)$','\n'.join(cargo),re.M)
    unexpected=[e for e in errors if not re.match(r'(?:test failed, to rerun pass |\d+ targets? failed:)',e)]
    result['valid']=bool(targets and result['passed'] and not incomplete and not unexpected
        and code==(101 if result['failed'] else 0)
        and len(failures)==result['failed'] and sorted(failures)==sorted(s[:2] for s in sites))
    return result

def matches(actual,stock):
    return actual['valid'] and stock['valid'] and all(
        actual.get(k)==stock.get(k) for k in (
            'command','code','inventory','suites','passed','ignored','failed','failures','failure_sites'))

def self_test():
    msg="""     Running tests/web.rs (web)
error: Cannot find module from browser fixture
test present ... ok
test another ... FAILED
thread 'another' (23) panicked at web/tests/web.rs:9:1:
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out
error: test failed, to rerun pass web
"""
    ref=report([],101,msg)
    assert matches(ref,ref)
    for old,new in [('another','changed'),('9:1','9:2'),('1 passed','2 passed'),
                    ('Running','Skipped'),('test result','truncated'),('test failed,','link failed,')]:
        assert not matches(report([],101,msg.replace(old,new)),ref)
    assert not matches(report([],1,msg),ref)
    assert not matches(report([],101,msg+'error: could not compile target\n'),ref)
    assert not matches(report([],0,''),report([],0,''))
