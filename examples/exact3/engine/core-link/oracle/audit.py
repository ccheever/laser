"""Compare the real adapter and verify that changing each K reply changes the result."""
import re

def prepare_audit(root,rust,work,run):
    from adapter.overlay import prepare
    dest=prepare(root,rust,work)
    from private import access
    from challenge import instrument
    access(dest/'engine/core-link/src',mixed=True)
    from peers import build
    peer=build(root,work,run,2,True)
    (work/'abi/audited.rs').write_text(instrument((work/'abi/cl.rs').read_text())+peer)
    run(2,'rustc','--edition=2021','--crate-type=rlib','--crate-name=cl_abi','-O','abi/audited.rs',
        '-Lnative=abi','-lstatic=cl','-lstatic=peer','-o','abi/libcl_abi.rlib')
    run(2,'rustc','--edition=2021','@benchdeps','-O','--crate-name=cl_mixed','--crate-type=rlib',
        '--extern=cl_abi=abi/libcl_abi.rlib','-Ldependency=abi',
        dest/'engine/core-link/src/lib.rs','-o','libcl_mixed.rlib')
    run(2,'rustc','--edition=2021','@deps','-Ldependency=abi','--extern=cl_mixed=libcl_mixed.rlib',
        '--extern=cl_abi=abi/libcl_abi.rlib',root/'oracle/cross.rs','-o','cross')
    run(2,'rustc','--edition=2021','@deps','-O','-Ldependency=abi','--extern=cl_mixed=libcl_mixed.rlib',
        '--extern=cl_abi=abi/libcl_abi.rlib',root/'oracle/box_check.rs','-o','box-check')
def audit(root,rust,work,run,evidence):
    prepare_audit(root,rust,work,run)
    from peers import tests
    tests(root,work,run,evidence)
    output=run(2,'./box-check')
    print(output,end='')
    evidence['rungs']['2'][-1].update({k:int(n) for k,n in re.findall(r'(\w+)=(\d+)',output)})
    run(2,'./box-check','--skip',skip_probe=True)
    for arg in ('','--skip','--discard','--discard-svg','--discard-tab'):
        skip=bool(arg)
        text=run(2,'./cross',*([arg] if arg else []),skip_probe=skip)
        print(text,end='')
        counts={k:int(v) for k,v in re.findall(r'(\w+)=(\d+)',text)}
        assert counts['entries']>0 and counts['svg_plans'] and counts['plain_plans']
        assert counts['tier_challenges']==(0 if arg=='--skip' else 6*counts['apps'])
        assert counts['font_cuts']==0 if arg=='--skip' else counts['font_cuts']>0
        assert counts['tab_plans']>0 and counts['reply_challenges']==(0 if arg=='--skip' else counts['checks'])
        if arg=='--discard':
            assert counts['individual_refusals']==counts['entries']
        if arg=='--discard-tab':
            assert counts['missing']==1 and 'K calls missing ["development"]' in text
        elif arg=='--discard-svg':
            assert counts['missing']==1 and 'K calls missing ["plan_tier2_text_promotions"]' in text
        else:
            assert counts['missing']==(counts['entries'] if skip else 0)
        evidence['rungs']['2'][-1].update(counts)

    run(2,'rustc','--edition=2021','@deps','-O','-Ldependency=abi','--extern=cl_mixed=libcl_mixed.rlib',
        '--extern=cl_abi=abi/libcl_abi.rlib',root/'oracle/argv.rs','-o','argv')
    output=run(2,'./argv')
    print(output,end='')
    evidence['rungs']['2'][-1].update({k:int(n) for k,n in re.findall(r'(\w+)=(\d+)',output)})
    for arg in ('--skip','--discard-step','--discard-message'):
        run(2,'./argv',arg,skip_probe=True)
    run(2,'rustc','--edition=2021','@deps','-O','-Ldependency=abi','--extern=cl_mixed=libcl_mixed.rlib',
        '--extern=cl_abi=abi/libcl_abi.rlib',root/'oracle/bindings.rs','-o','binding-test')
    output=run(2,'./binding-test')
    print(output,end='')
    evidence['rungs']['2'][-1].update({k:int(n) for k,n in re.findall(r'(\w+)=(\d+)',output)})
