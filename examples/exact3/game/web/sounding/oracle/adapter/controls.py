"""Check the exact staged methods, including substitutions with identical results."""
import collections,hashlib,json,re,shutil
from pathlib import Path as P

def functions(s):
    counts=collections.Counter()
    for m in re.finditer(r'(?m)^ *(?:pub(?:\(crate\))? )?fn (\w+)\s*\(',s):
        label=m[1]+'#'+str(counts[m[1]])
        counts[m[1]]+=1
        start=s.index('{',m.end())
        depth=1
        for end in range(start+1,len(s)):
            depth+=(s[end]=='{')-(s[end]=='}')
            if depth==0:break
        assert depth==0
        yield label,(start+1,end)

def receipt(body):
    return dict(calls=re.findall(r'\bk::([a-z]\w*)\s*\(',body),
                sha256=hashlib.sha256(body.encode()).hexdigest())

def inventory(name,source,dst):
    files={'guide':{'bridge':'lib','solver':'physics'},
           'sky':{'sky':'sky','vortex':'vortex'},
           'sounding':{'lib':'lib'}}[name]
    plan={}
    catalog={}
    for leaf,original in files.items():
        target=dst/(leaf+'.rs')
        adapter=target.read_text()
        stock=(source/'src'/(original+'.rs')).read_text()
        roots=dict(functions(stock))
        for method,(a,b) in functions(adapter):
            block=adapter[a:b]
            stamp=receipt(block)
            if not stamp['calls']:continue
            key=leaf+'.'+method
            x,y=roots[method]
            catalog[key]=stamp
            plan[key]=(target,adapter,a,b,stock[x:y])
        if leaf=='vortex':
            a=adapter.index('const VORTEX_STEPS')
            b=adapter.index('    fn parameters(')
            x=stock.index('const VORTEX_STEPS')
            y=stock.index('    fn parameters(')
            catalog['constants']=receipt(adapter[a:b])
            catalog['constants']['calls']=receipt(P('oracle/adapter/constants.rs').read_text())['calls']
            plan['constants']=(target,adapter,a,b,stock[x:y])
    assert catalog and all(stamp['calls'] for stamp in catalog.values())
    return catalog,plan

def gate(expected,actual):
    if actual!=expected:
        changed=[k for k in set(actual)|set(expected) if actual.get(k)!=expected.get(k)]
        raise RuntimeError('adapter changed or bypassed: '+str(changed))

def audit(name,source,dst,compile_control):
    work=dst.parent/'controls'
    work.mkdir(exist_ok=True)
    for f in dst.iterdir():
        if f.is_file():shutil.copyfile(f,work/f.name)
    catalog,plan=inventory(name,source,work)
    expected=json.loads(P('oracle/adapter/inventory.json').read_text())
    gate(expected,catalog)
    refused=[]
    for key,(target,adapter,a,b,body) in plan.items():
        # Restore the actual original Rust method. The build must still
        # type-check before its rejection can count as a control.
        variant=adapter[:a]+body+adapter[b:]
        if key.startswith(('sky.sync#','sky.until#')):
            variant=variant.replace('held: Option<Owner>,','held: Option<(Owner, StormSky)>,')
            variant=variant.replace('self.held.as_ref()==Some(owner)','self.held.as_ref().map(|pair| &pair.0)==Some(owner)').replace('self.held.as_ref().unwrap(),0','&self.held.as_ref().unwrap().0,0').replace('self.held=Some(owner.clone());','self.held=Some((owner.clone(),*value.unwrap()));')
        if name=='sounding':
            variant=variant.replace('math::{Pose','math::{sin_cos, Pose').replace('Drift as Base}', 'Drift as Base, PROPS}')
        try:
            target.write_text(variant)
            compile_control(work/('bridge.rs' if name=='guide' else 'lib.rs'))
            changed,_=inventory(name,source,work)
            try:gate(expected,changed)
            except RuntimeError as failure:
                assert key in str(failure)
            else:raise AssertionError('accepted original Rust answer '+key)
            # Also reject an edit that keeps the call list intact and drops
            # its results. This additional source check needs no link.
            ignored=dict(catalog)
            ignored[key]=receipt('let _ = (||{'+adapter[a:b]+'})();'+body)
            ignored[key]['calls']=expected[key]['calls']
            try:gate(expected,ignored)
            except RuntimeError:refused.append(key)
            else:raise AssertionError('accepted discarded answer '+key)
        finally:target.write_text(adapter)
    return dict(entries=len(catalog),metadata_builds=len(plan),refused=len(refused),methods=refused)
