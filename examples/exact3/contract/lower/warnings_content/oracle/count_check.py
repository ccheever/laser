"""Link a clean copy of counts.rs and the installed adapter to the same syntax types."""
from pathlib import Path
import json,shutil,re

def compare(run,tree,work,oracle):
    d=work/'count_jobs'
    (d/'wc').mkdir(exist_ok=True,parents=True)
    (d/'abi').mkdir(exist_ok=True)
    bindings=(work/'abi/content.rs').read_text()
    for name,counter in [('count_plan','PLANS'),('content','VISITS'),('count_walk','WALKS')]:
        pattern=r'^pub fn cl_warnings_'+name+r'\(.*?\{'
        bindings,n=re.subn(pattern,lambda m:m[0]+f'\n    crate::{counter}.fetch_add(1,crate::Ordering::Relaxed);',bindings,flags=re.M)
        assert n==1,name
    skip={'walk':'0','type':'0','sites':'true'}
    for i,(name,default) in enumerate(skip.items(),1):
        pattern=r'^pub fn cl_warnings_count_'+name+r'\(.*?\{'
        patch=f'\n    if crate::SKIP.load(crate::Ordering::Relaxed)=={i} {{ eprintln!("skipped {name}"); return Ok({default}); }}'
        bindings,n=re.subn(pattern,lambda m:m[0]+patch,bindings,flags=re.M)
        assert n==1,name
    # Keep both actual K calls for this fault. A counter alone cannot
    # detect an adapter that ignores the returned diagnostics.
    start=bindings.index('pub fn cl_warnings_content(')
    end=bindings.index('    Ok(out_ret)',start)
    assert '\n}' not in bindings[start:end] and 'laser_cl_warnings_content(' in bindings[start:end]
    bindings=bindings[:end]+"""
    if op==21 && crate::DROP_REPLY.load(crate::Ordering::Relaxed) { return Ok(0); }
"""+bindings[end:]
    start=bindings.index('pub fn cl_warnings_count_walk(')
    end=bindings.index('    Ok(out_ret)',start)
    assert '\n}' not in bindings[start:end] and 'laser_cl_warnings_count_walk(' in bindings[start:end]
    bindings=bindings[:end]+"""
    if crate::DROP_BINDING.load(crate::Ordering::Relaxed) && out_ret==0 {
        for e in events.chunks_exact(5) {
            if e[0]==54 && e[2]!=u32::MAX && t[e[1] as usize+37]==1 {
                eprintln!("discarded numeric binding");
                t[e[1] as usize+37]=2;
            }
        }
    }
"""+bindings[end:]
    (d/'abi/content.rs').write_text(bindings)
    shutil.copyfile(tree/'contract/lower/src/warnings/counts.rs',d/'original.rs')
    shutil.copyfile(oracle/'count_random.rs',d/'probe.rs')
    shutil.copyfile(oracle/'count_bounds.rs',d/'count_bounds.rs')
    shutil.copyfile(oracle/'count_cases.inc',d/'cases.inc')
    adapter=oracle/'adapter'
    shutil.copyfile(adapter/'tree.rs',d/'wc/tree.rs')
    (d/'wc/counts.rs').write_text((adapter/'counts.inc').read_text()+(adapter/'count_driver.inc').read_text())
    prefix,rest=(adapter/'mod.rs').read_text().split('// HARVEST')
    body=prefix+rest.split('// ADAPTER')[1]
    (d/'wc/mod.rs').write_text(body.replace('use wc_ffi as api','use crate::wc_ffi as api'))
    import stage
    loans=stage.stage(tree,work/'types-loan')
    stage.loan_types(tree,loans,True)
    raw=run(['cargo','build','--offline','--locked','-p','contract-lower','--release','--message-format=json'],loans)
    (work/'count-artifacts.jsonl').write_text(raw)
    libs={r['target']['name']:Path(f) for r in map(json.loads,raw.splitlines())
          if r['reason']=='compiler-artifact' for f in r['filenames'] if f.endswith(('.rlib','.so','.dylib'))}
    flags=[]
    for directory in sorted({p.parent for p in libs.values()}):
        flags+=['-L','dependency='+str(directory)]
    for lib in ('contract_lower','contract_syntax','contract_types'):
        flags+=['--extern',lib+'='+str(libs[lib])]
    run(['rustc','--edition=2021','-Cpanic=abort','-O','-Awarnings','probe.rs','-L..','-lstatic=content',*flags],d)
    skipped=run(['./probe','--substitute-rust'],d,failure=True)
    assert 'count adapter bypassed K' in skipped
    for name in skip:
        fault=run(['./probe','--skip-'+name],d,failure=True)
        assert 'skipped '+name in fault and 'panicked' in fault,(name,fault[-250:])
    replaced=run(['./probe','--replace-reply'],d,failure=True)
    assert 'first differing count job' in replaced,replaced[-400:]
    replaced=run(['./probe','--replace-binding'],d,failure=True)
    assert 'discarded numeric binding' in replaced and 'changed component binding' in replaced,replaced[-400:]
    bounds=run(['./probe','--bounds'],d)
    malformed,depth=map(int,re.findall(r'\d+',bounds))
    assert malformed>0 and depth>=16384
    print(bounds.strip(),flush=True)
    result=run(['./probe'],d)
    cases,diagnostics=map(int,result.split())
    assert cases>=1_000_000 and diagnostics>0
    print(f'Exact count visitor comparison: {cases} jobs, {diagnostics} diagnostics',flush=True)
    return dict(malformed=malformed,depth=depth,jobs=cases,diagnostics=diagnostics,seed=813,rust_substitution_rejected=True,reply_replacement_rejected=True,binding_replacement_rejected=True,component_walks=1,service_skips_rejected=list(skip))
