"""Count completed calls in the generated FFI, including the skipped-K control."""
import re

def audit(root,rust,work,run,evidence):
    from adapter.overlay import prepare
    dest=prepare(root,rust,work)
    # Expose the private entry only for the differential executable.
    src=dest/'engine/core-link/src'
    with (src/'style.rs').open('a') as f: print((root/'oracle/box_probe.rs').read_text(),file=f)
    with (src/'lib.rs').open('a') as f: print('\npub use style::probe_lower;',file=f)
    code=(work/'abi/cl.rs').read_text()
    check='LaserError::from_status(st)?;'
    assert check in code
    counter='pub static CALLS: std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);\n'
    (work/'abi/audited.rs').write_text(counter+code.replace(check,check+
        'crate::CALLS.fetch_add(1,std::sync::atomic::Ordering::Relaxed);'))
    run(2,'rustc','--edition=2021','--crate-type=rlib','--crate-name=cl_abi','-O','abi/audited.rs',
        '-Lnative=abi','-lstatic=cl','-o','abi/libcl_abi.rlib')
    run(2,'rustc','--edition=2021','@benchdeps','--crate-name=cl_mixed','--crate-type=rlib',
        '--extern=cl_abi=abi/libcl_abi.rlib','-Ldependency=abi',
        dest/'engine/core-link/src/lib.rs','-o','libcl_mixed.rlib')
    run(2,'rustc','--edition=2021','@deps','-Ldependency=abi','--extern=cl_mixed=libcl_mixed.rlib',
        '--extern=cl_abi=abi/libcl_abi.rlib',root/'oracle/cross.rs','-o','cross')
    run(2,'rustc','--edition=2021','@deps','-O','-Ldependency=abi','--extern=cl_mixed=libcl_mixed.rlib',
        '--extern=cl_abi=abi/libcl_abi.rlib',root/'oracle/box_check.rs','-o','box-check')
    output=run(2,'./box-check')
    print(output,end='')
    evidence['rungs']['2'][-1].update({k:int(n) for k,n in re.findall(r'(\w+)=(\d+)',output)})
    run(2,'./box-check','--skip',skip_probe=True)
    for skip in (False, True):
        text=run(2,'./cross',*(['--skip'] if skip else []),skip_probe=skip)
        print(text,end='')
        counts={k:int(v) for k,v in re.findall(r'(\w+)=(\d+)',text)}
        assert counts['entries']>0 and counts['missing']==(counts['entries'] if skip else 0)
        evidence['rungs']['2'][-1].update(counts)

    run(2,'rustc','--edition=2021','@deps','-O','--extern=cl_abi=abi/libcl_abi.rlib',root/'oracle/argv.rs','-o','argv')
    output=run(2,'./argv')
    print(output,end='')
    evidence['rungs']['2'][-1].update({k:int(n) for k,n in re.findall(r'(\w+)=(\d+)',output)})
    run(2,'./argv','--skip',skip_probe=True)
    run(2,'rustc','--edition=2021','@deps','-O','-Ldependency=abi','--extern=cl_mixed=libcl_mixed.rlib',
        '--extern=cl_abi=abi/libcl_abi.rlib',root/'oracle/bindings.rs','-o','binding-test')
    output=run(2,'./binding-test')
    print(output,end='')
    evidence['rungs']['2'][-1].update({k:int(n) for k,n in re.findall(r'(\w+)=(\d+)',output)})
