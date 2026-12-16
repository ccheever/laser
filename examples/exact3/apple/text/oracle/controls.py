"""Challenge each binding with the answer it would see on a stock bypass.

The trace is inside the generated boundary, independent of the caller.
The negative executable returns the same answer from the caller. A value
comparison alone accepts it. The entry trace must reject it.
"""
from build import *

def bindings():
    rows={}
    for module,path in [('unit','abi/unit.rs'),('styled','styledabi/styled.rs'),
                        ('bucket','bucketabi/bucket.rs'),('tier','tierabi/tier.rs')]:
        text=(work/path).read_text()
        pattern=r'pub fn (r#\w+|apple_\w+)\([^\n]+\) -> Result<[^\n]+?\{'
        def instrument(m):
            entry=m[1].replace('r#','')
            assert entry not in rows
            rows[entry]=module
            return m[0]+'\nprintln!("entered '+entry+'");'
        text=re.sub(pattern,instrument,text)
        (work/(module+'_probe.rs')).write_text(text)
    return rows

def cases():
    samples={}
    for row in (root/'oracle/vectors.txt').read_text().splitlines():
        name,params,answer=json.loads(row)
        args=','.join(str(v).lower() for v in params)
        if answer:samples[name]=('',f'unit::{name}({args})',str(answer).lower())
    create='let mut a=styled::host::Session::new(1).unwrap();a.create(0).unwrap();'
    append='assert!(a.append(0,b"",&[0;26],true).unwrap());'
    publish='a.publish(0,&mut [0;28],&mut [0;12],&mut [0;3])'
    bucket='let mut b=bucket::host::Session::new(1).unwrap();b.create(0).unwrap();'
    commit='b.commit(0,b"x",&[0;26],2,0,1,2,3)'
    samples.update({
        'append':(create,'a.append(0,b"x",&[0;14],false)','true'),
        'size':(create+append,'a.size(0)','12'),
        'publish':(create+append,publish,'true'),
        'finish':(create+append+publish+'.unwrap();','a.finish(0,0)','true'),
        'commit':(bucket,commit,'true'),
        'hit':(bucket+commit+'.unwrap();','b.hit(0,b"x",&[0;26],2,0,&mut [0;3])','true')})
    sample=len(re.search(r'\(Direction::Ltr, "(.*?)"\)',(Path(os.environ['RUST_TREE'])/'apple/src/tier2_text.rs').read_text())[1].encode())
    for name,args,value in [
        ('apple_session_tier2_invalidate_env','0','1'),('apple_text_reflow_width','0','0x42a00000'),
        ('apple_text_intersects','0,0,0,0','true'),('apple_text_place','&mut [0;5],0,0,1','true'),
        ('apple_session_stress_reflow','&[0;3],0,0,&mut [0;28]','true'),
        ('apple_text_record','0,0,0,&[],&[],&mut [0;32]','32'),
        ('apple_session_stress_prepare','0,&mut [0;512]',str(sample)),
        ('apple_tier2_benchmark_into','12,7,true','7'),('apple_session_tier2_benchmark','499','3'),
        ('apple_text_sweep','0','304'),('apple_text_weight','400,350','400')]:
        samples[name]=('',f'tier::{name}({args})',value)
    return samples

def controls():
    entries=bindings()
    probes=cases()
    assert set(entries)==set(probes),set(entries)^set(probes)
    driver=[f'#[allow(dead_code,unused_imports)] #[path="{mod}_probe.rs"] mod {mod};' for mod in sorted(set(entries.values()))]
    driver+=['fn main(){']
    for name,(setup,call,answer) in probes.items():
        driver+=[f'{{ {setup} println!("probe {name}"); let answer=if cfg!(bypass="{name}") {{ {answer} }} else {{ {call}.unwrap() }}; assert_eq!(answer,{answer}); println!("end"); }}']
    driver+=['}']
    (work/'control.rs').write_text('\n'.join(driver))
    refused=[]
    for skip in ['',*sorted(entries)]:
        run(['rustc','--edition=2021','--cfg',f'bypass="{skip}"','control.rs','-Lnative=.',
             '-lstatic=apple_text','-lstatic=styled','-lstatic=bucket','-lstatic=appletexttier','-o','control'])
        log=run(['./control'])
        observed={entry for entry in entries if f'probe {entry}\nentered {entry}\nend' in log}
        missing=set(entries)-observed
        if skip:
            assert missing=={skip},(skip,missing)
            refused.append(skip)
        else:assert not missing,missing
    return dict(entries=len(entries),refused=len(refused),skipped=refused)
if __name__=='__main__':print(controls())

def live_trace():
    """Rerun selected untouched tests with only the generated bindings traced."""
    from collections import Counter
    tree=work/'ref'
    target=tree/'apple/src/lib.rs'
    original=target.read_text()
    staged=original
    for name,p in [('unit','abi/unit.rs'),('styled','styledabi/styled.rs'),('bucket','bucketabi/bucket.rs'),('tier','tierabi/tier.rs')]:
        assert str(work/p) in staged
        staged=staged.replace(str(work/p),str(work/(name+'_probe.rs')))
    traces={}
    try:
        target.write_text(staged)
        for scope,package,args,required in [
            ('styled','session',['--test','styled'],{'append','publish','finish','size','apple_text_offer'}),
            ('cache','session',['--lib','mac_text::tests'],{'hit','commit','apple_text_label','apple_text_for_plan'}),
            ('dependent','origin',['--lib'],set())]:
            log=run(['cargo','test','--offline','--locked','-p','exact-apple-'+package,*args,
                     '--','--nocapture','--test-threads=1'],cwd=tree)
            entries=Counter(re.findall(r'entered (\w+)',log))
            assert required<=set(entries),(scope,entries)
            passed=int(re.search(r'test result: ok\. (\d+) passed',log)[1])
            assert passed>0
            traces[scope]=dict(passed=passed,calls=dict(entries))
    finally:
        target.write_text(original)
    return traces
