from pathlib import Path
import os, re, shutil
from install import install

def counts(result):
    rows=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',result)
    assert rows
    return dict(zip(('passed','failed','ignored'),(sum(map(int,col)) for col in zip(*rows))))

def integrate(tree,work,run,probes=False):
    from harvest import overlay
    path=overlay(tree,'adapted')
    install(path/'contract/lower/src',False,probes)
    bindings=(work/'abi/controls.rs').read_text()
    i=bindings.index('{',bindings.index('pub fn cl_controls_run('))+1
    bindings=bindings[:i]+'''
    if let Ok(path)=std::env::var("CL_TRACE"){
        use std::io::Write;
        writeln!(std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap(),"{op}").unwrap();
    }
    '''+bindings[i:]
    (work/'bindings.rs').write_text(bindings)
    run('bindings','rustc','--edition=2024','--crate-name','cl_ffi','--crate-type=rlib','bindings.rs',
        '-O','-L','.','-l','static=controls','-o','libcl_ffi.rlib',rung=3)
    flags='\x1f'.join(['-L',f'dependency={work}','--extern',f'cl_ffi={work}/libcl_ffi.rlib'])
    os.environ.update(CARGO_ENCODED_RUSTFLAGS=flags,CARGO_ENCODED_RUSTDOCFLAGS=flags,
        CARGO_PROFILE_DEV_DEBUG='0',RUST_TEST_THREADS='2')
    results={}
    for package in ['contract-lower','exact-core-eval']:
        trace=work/(package+'.trace')
        trace.unlink(missing_ok=True)
        os.environ['CL_TRACE']=str(trace)
        log=run(package,'cargo','test','--offline','--locked','-p',package,cwd=path,rung=3)
        info=counts(log)
        info['ops']=sorted(set(int(op) for op in trace.read_text().splitlines()))
        assert info['passed'] and info['ops']
        results[package]=info
        print(package,info,flush=True)
    return results
