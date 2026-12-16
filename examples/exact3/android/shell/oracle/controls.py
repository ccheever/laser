"""Build one stock-answer substitution at a time, outside the source checkout."""
from pathlib import Path
import os, re, subprocess

def entries(source):
    return re.findall(r'(?m)^\s*(?:pub(?:\(crate\))? )?fn (\w+)(?:<[^>]*>)?\(',source)

def body(source,name):
    start=source.index('{',source.index('fn '+name+'('))
    depth=0
    for end in range(start,len(source)):
        if source[end]=='{':
            depth+=1
        elif source[end]=='}':
            depth-=1
            if not depth:
                return source[start+1:end]
    raise ValueError(name)

def public_substitutions(work,run,args,root):
    abi=work/'abi'
    view=(root/'view.rs').read_text()
    originals={key:(abi/key).read_text() for key in
               ('public-view.rs','public-clock.rs','public-register.rs')}
    # Exercise the real adapter entry, including its binding calls, before
    # substituting the unmodified view computation or the stock clock value.
    replacements={
        'union':(body(view,'union'),'union discarded'),
        'valid_extent':('let pixels=[w,h];'+body(view,'valid_extent'),'valid_extent discarded'),
        'derive':(body(view,'derive'),'derive discarded'),
        'start':('Self(real.wrapping_sub(boot),real<boot)','clock request discarded'),
        'wall_at':('self.0.wrapping_add(boottime)','clock request discarded'),
        'time_ns':('let t=rustix::time::clock_gettime(clock); crate::stock_time(t.tv_sec,t.tv_nsec)','clock request discarded'),
        'sample':('match (launch,step) { (true,0)=>1,(true,1)|(false,0)=>2,_=>3 }','clock request discarded'),
        'boottime_ns':('crate::reference_clock::boottime_ns()','clock request discarded'),
        'monotonic_ns':('crate::reference_clock::monotonic_ns()','clock request discarded'),
        'for_activity':('Self(1u64.wrapping_sub(2),true)','clock request discarded'),
        'stamps':('(self.0.wrapping_add(2),3)','clock request discarded'),
        'stamp_ns':('crate::stock_time(seconds as i64,nanos as i64)','clock request discarded'),
        'registration':('if !success { -1 } else { match done { 0..=2=>done as i32+1,3=>65542,_=>-1 } }',
                        'registration discarded'),
    }
    targets=[(key,name) for key,src in originals.items() for name in entries(src) if name!='fmt']
    assert sorted(name for _,name in targets)==sorted(replacements),targets
    rejected=[]
    for key,name in targets:
        path=abi/key
        original=originals[key]
        old=body(original,name)
        answer,message=replacements[name]
        # FnOnce must be sampled just once even in the negative control.
        split=old.index(';')+1 if name=='start' else 0
        injected=old[:split]+'\nlet _discard={'+old[split:]+'};\n'+answer+'\n'
        assert original.count(old)==1
        trace=work/('control-'+name+'.calls')
        try:
            path.write_text(original.replace(old,injected))
            run(*(a for a in args if a!='-O'),'-Copt-level=0','-Coverflow-checks=yes','oracle/public.rs','-L',work,
                '-lstatic=ash','-o',work/'substitution')
            result=subprocess.run([work/'substitution','changed'],capture_output=True,text=True,
                                  env=dict(os.environ,ASH_CALLS=str(trace)),timeout=60)
            assert result.returncode==101 and message in result.stderr,(name,result.stderr[:512])
            rejected.append(name)
        finally:
            path.write_text(original)
    return dict(entries=len(targets),refused=len(rejected),names=rejected)

def jni_substitutions(src,work,run,edits):
    # A stock substitution must remove the expected discrepancy for that
    # exact caller. Count only successful full comparisons in the control.
    targets=[]
    shadow=work/'stock-answer'
    (shadow/'android').mkdir(parents=True,exist_ok=True)
    for file in ('view_reports.rs','status.rs'):
        data=(src/'android'/file).read_text()
        (shadow/'android'/file).write_text(data)
        targets.extend((file,name) for name in re.findall(r'(?m)^pub\(crate\) fn (\w+)',data))
    ops={'changed':0,'insets':1,'report_to':2}
    assert sorted(name for _,name in targets)==sorted(ops),targets
    refused=[]
    try:
        os.environ['ASH_SRC']=str(shadow)
        for file,name in targets:
            op=ops[name]
            p=shadow/'android'/file
            original=p.read_text()
            # Replace exactly this entry by a reexport of the pinned body.
            module='reports' if file=='view_reports.rs' else 'status'
            p.write_text(original.replace('pub(crate) fn '+name,
                         f'pub(crate) use crate::original::{module}::{name};\n#[cfg(any())]\npub(crate) fn '+name))
            run('rustc','--edition=2021','-O','-Coverflow-checks=yes','oracle/jvm.rs',
                '-L',work,'-lstatic=ash','-o',work/'jni-control')
            controls=[binding for binding,caller in edits if caller==op]
            assert controls,name
            for binding in controls:
                counts=run(work/'jni-control',binding,str(op))
                expected=[0]*3
                expected[op]=1_000_000
                assert counts.strip()==str(expected),(name,binding,counts)
            refused.append(name)
            p.write_text(original)
    finally:
        os.environ['ASH_SRC']=str(src)
    return dict(entries=len(targets),refused=len(refused),names=refused)
