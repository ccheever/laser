"""Challenge each binding with the answer it would see on a stock bypass.

The trace is inside the generated boundary, independent of the caller.
The negative executable returns the same answer from the caller. A value
comparison alone accepts it. The entry trace must reject it.
"""
from build import *

def bindings():
    rows={}
    for module,path in [('unit','abi/unit.rs'),('styled','styledabi/styled.rs'),
                        ('bucket','bucketabi/bucket.rs'),('tier','tierabi/tier.rs'),('flow','flowabi/flow.rs'),('fonts','fontsabi/fonts.rs')]:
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
    publish='a.publish(0,1,0,false,&mut [0;28],&mut [0;12],&mut [0;3],&mut [0;29])'
    bucket='let mut b=bucket::host::Session::new(1).unwrap();b.create(0).unwrap();'
    commit='b.commit(0,b"x",&[0;26],2,0,1,2,3)'
    samples.update({
        'append':(create,'a.append(0,b"x",&[0;14],false)','true'),
        'size':(create+append,'a.size(0)','12'),
        'publish':(create+append,publish,'1'),
        'finish':(create+append+publish+'.unwrap();','a.finish(0,0)','true'),
        'candidate':(bucket,'b.candidate(0,1,0,&[0;14],&[0;26],false,0,0,2,0,0,0,1,0)','4294967295u64'),
        'window_slot':(bucket,'b.window_slot(0,129)','1'),
        'commit':(bucket,commit,'true'),
        'hit':(bucket+commit+'.unwrap();','b.hit(0,b"x",&[0;26],2,0,&mut [0;3])','true')})
    flow='let mut f=flow::host::Session::new(1).unwrap();f.create(0).unwrap();'
    begin='f.flow_begin(0,0,1,0,0)'
    step='f.flow_step(0,0,0,0,&mut [0;3])'
    font='let mut t=fonts::host::Session::new(1).unwrap();t.create(0).unwrap();'
    add='t.font_add(0,1,2,7)'
    samples.update({
        'flow_begin':(flow,begin,'true'),
        'flow_step':(flow+begin+'.unwrap();',step,'5'),
        'flow_end':(flow+begin+'.unwrap();'+step+'.unwrap();','f.flow_end(0,0,&mut [0;28])','true'),
        'font_add':(font,add,'true'),
        'font_get':(font+add+'.unwrap();','t.font_get(0,1,2)','7'),
        'font_read':(font+add+'.unwrap();','t.font_read(0,0,&mut [0;2])','7'),
        'font_pop':(font+add+'.unwrap();','t.font_pop(0)','7')})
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
    driver+=['fn main(){let mode=std::env::args().nth(1).unwrap_or_default();']
    for name,(setup,call,answer) in probes.items():
        # Deliberately perturb the binding return in a separate pass. If the
        # caller substitutes a known-good answer after entering K, the
        # perturbation will disappear. Compile one substitution per entry.
        driver+=[f'''{{
            {setup}
            println!("probe {name}");
            let omit=cfg!(bypass="{name}") && mode.is_empty();
            let perturb=mode=="invert" || mode=="substitute";
            let received=if omit {{ {answer} }} else {{
                let v={call}.unwrap();
                if perturb {{ !v }} else {{ v }}
            }};
            let observed=if cfg!(bypass="{name}") && mode=="substitute" {{ {answer} }} else {{ received }};
            let expected=if perturb {{ !({answer}) }} else {{ {answer} }};
            if observed!=expected {{println!("discarded {name}");std::process::exit(17);}}
            println!("end");
        }}''']
    driver+=['}']
    (work/'control.rs').write_text('\n'.join(driver))
    refused=[]
    for skip in ['',*sorted(entries)]:
        run(['rustc','--edition=2021','--cfg',f'bypass="{skip}"','control.rs','-Lnative=.',
             '-lstatic=apple_text','-lstatic=styled','-lstatic=bucket','-lstatic=appletexttier','-lstatic=flow','-lstatic=fonts','-o','control'])
        log=run(['./control'])
        observed={entry for entry in entries if f'probe {entry}\nentered {entry}\nend' in log}
        missing=set(entries)-observed
        if skip:
            assert missing=={skip},(skip,missing)
            replaced=run(['./control','substitute'],negative=True)
            assert commands[-1]['exit']==17 and replaced.endswith(f'entered {skip}\ndiscarded {skip}\n')
            refused.append(skip)
        else:
            assert not missing,missing
            run(['./control','invert'])
    return dict(entries=len(entries),refused=len(refused),skipped=refused,substitutions_refused=len(refused))
if __name__=='__main__':print(controls())

def live_trace():
    """Rerun selected untouched tests with only the generated bindings traced."""
    from collections import Counter
    tree=work/'ref'
    target=tree/'apple/src/lib.rs'
    original=target.read_text()
    staged=original
    for name,p in [('unit','abi/unit.rs'),('styled','styledabi/styled.rs'),('bucket','bucketabi/bucket.rs'),('tier','tierabi/tier.rs'),('flow','flowabi/flow.rs'),('fonts','fontsabi/fonts.rs')]:
        assert str(work/p) in staged
        staged=staged.replace(str(work/p),str(work/(name+'_probe.rs')))
    traces={}
    try:
        target.write_text(staged)
        for scope,package,args,required in [
            ('styled','session',['--test','styled'],{'append','publish','finish','size'}),
            ('cache','session',['--lib','mac_text::tests'],{'hit','commit','candidate','window_slot','apple_text_for_plan'}),
            ('dependent','origin',['--lib'],set())]:
            log=run(['cargo','test','--offline','--locked','-p','exact-apple-'+package,*args,
                     '--','--nocapture','--test-threads=1'],cwd=tree)
            entries=Counter(re.findall(r'entered (\w+)',log))
            assert required<=set(entries),(scope,entries)
            if scope=='styled':
                # Width is now produced by publish, inside the same K owner call.
                assert entries['publish']==entries['finish']==entries['size']
            passed=int(re.search(r'test result: ok\. (\d+) passed',log)[1])
            assert passed>0
            traces[scope]=dict(passed=passed,calls=dict(entries))
    finally:
        target.write_text(original)
    return traces
