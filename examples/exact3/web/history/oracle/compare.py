"""Report both sets of failures. check.py requires the same failing test names
and the same counts in both; different failure text is reported, not gated."""
import json, os, re, subprocess
from pathlib import Path

PACKAGES={'exact-static-web':'web','exact-web-routes-check':'web/tests/routes'}

def binary(log,test):
    # The test binary that ran `test`: the last Running header before it.
    path=None
    for line in Path(log).read_text().splitlines():
        m=re.match(r'^\s+Running \S+ \((.+)\)$',line)
        if m: path=m[1]
        if line.startswith('test '+test+' ... '): return path
    raise AssertionError((log,test))

def rerun(work,pkg,test,failing,pairs=8):
    """Run one test alone on both binaries, alternating which goes first,
    from each tree's package directory, for up to `pairs` pairs. Stop once
    the side that passed in the suite has failed with a panic at the same
    place as the side that failed, and the failing side has passed. Only
    then is the difference noise."""
    passing='stock' if failing=='linked' else 'linked'
    places={'stock':set(),'linked':set()}
    passed={'stock':0,'linked':0}
    env=dict(os.environ,RUST_TEST_THREADS='2',
             NODE_OPTIONS='--require="'+str(Path('../oracle/tempdir.cjs').resolve())+'"')
    env.pop('HISTORY_CALLS',None)
    sides={'stock':(work/'stock',binary(work/('stock-'+pkg+'.log'),test)),
           'linked':(work/'linked',binary(work/(pkg+'.log'),test))}
    failed={'stock':0,'linked':0}
    runs=[]
    for i in range(pairs):
        for side in (['stock','linked'] if i%2==0 else ['linked','stock']):
            tree,exe=sides[side]
            p=subprocess.run([exe,'--exact',test,'--nocapture'],cwd=tree/PACKAGES[pkg],env=env,
                             capture_output=True,text=True)
            ok=p.returncode==0 and '1 passed' in p.stdout
            failed[side]+=not ok
            passed[side]+=ok
            places[side].update(re.findall(r"panicked at (\S+?:\d+):",p.stdout+p.stderr))
            runs.append(dict(side=side,passed=ok,tail=(p.stdout+p.stderr)[-600:]))
        noise=passed[failing]>0 and bool(places[passing]&places[failing])
        if noise: break
    return dict(pairs=i+1,failed=failed,passed=passed,places={k:sorted(v) for k,v in places.items()},noise=noise,runs=runs)

def sections(path):
    # Compare failure text including expected values. Exclude only process
    # identifiers, scratch names, ephemeral ports and test runner timing.
    raw=Path(path).read_text()
    values={}
    for name,s in re.findall(r"^---- (.+?) stdout ----\n(.*?)(?=^---- |^failures:|\Z)", raw, re.M|re.S):
        s=re.sub(r"\(\d+\) panicked at","panicked at",s)
        s=s.replace("$TMPDIR/linked/","$TMPDIR/tree/").replace("$TMPDIR/stock/","$TMPDIR/tree/")
        s=re.sub(r"\$TMPDIR/\.tmp[A-Za-z0-9]+/","$TMPDIR/.tmp/",s)
        s=re.sub(r"\b127\.0\.0\.1:\d+","127.0.0.1:PORT",s)
        s=re.sub(r"finished in [0-9.]+s","finished in SEC",s)
        s=re.sub(r"(?m)^    Finished `test` profile (.+?) in (?:\d+m )?[0-9.]+s$",r"    Finished `test` profile \1 in SEC",s)
        s=re.sub(r"(?m)^(Ran \d+ test.*|\(fail\).*?) \[[0-9.]+m?s\]$",r"\1 [TIME]",s)
        values[name]=s.strip().splitlines()
    return values

def difference(stock,linked):
    output={}
    for name in ['exact-static-web','exact-web-routes-check']:
        control=stock[name]
        trial=linked[name]
        assert len(control['failures'])==control['failed']
        assert len(trial['failures'])==trial['failed']
        a=set(control['failures'])
        b=set(trial['failures'])
        output[name]=dict(stock_only=sorted(a-b),linked_only=sorted(b-a),both=sorted(a&b),
            stock=[control[k] for k in ['passed','failed','ignored']],
            linked=[trial[k] for k in ['passed','failed','ignored']],
            calls=sum(trial['calls'].values()))
        if 'diagnostics' in control and 'diagnostics' in trial:
            before=sections(control['diagnostics'])
            after=sections(trial['diagnostics'])
            shared=a&b
            output[name]['missing_diagnostics']=sorted(shared-(before.keys()&after.keys()))
            output[name]['different_diagnostics']=sorted(k for k in shared&before.keys()&after.keys()
                                                       if before[k]!=after[k])
    return output

if __name__=='__main__':
    control=json.loads(Path('stock.json').read_text())
    integration=json.loads(Path('integration.json').read_text())
    assert integration['rust_pin']==control['pin']
    print(json.dumps(difference(control,integration['rung3']),indent=2))
