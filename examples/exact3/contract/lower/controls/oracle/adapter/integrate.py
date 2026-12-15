import os, re, json
from install import install, add_probes

def counts(result):
    rows=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',result)
    assert rows
    return dict(zip(('passed','failed','ignored'),(sum(map(int,col)) for col in zip(*rows))))

def integrate(tree,work,run):
    from harvest import overlay
    path=overlay(tree,'adapted')
    lower=path/'contract/lower/src'
    install(lower)
    bindings=(work/'abi/controls.rs').read_text()
    for function,code in [('run','op'),('accept_tokens','39'),('media_accept','40')]:
        i=bindings.index('{',bindings.index('pub fn cl_controls_'+function+'('))+1
        bindings=bindings[:i]+'super::controls_trace('+code+');'+bindings[i:]
    bindings+='''
fn controls_trace(op:u32){
    if std::env::var("CL_OMIT_OP").ok().and_then(|s|s.parse().ok())==Some(op) {
        panic!("blocked K operation {}",op);
    }
    if let Ok(path)=std::env::var("CL_TRACE"){
        use std::io::Write;
        std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap().write_all(&[op as u8]).unwrap();
    }
}
'''
    (work/'bindings.rs').write_text(bindings)
    run('bindings','rustc','--edition=2024','--crate-name','cl_ffi','--crate-type=rlib','bindings.rs',
        '-O','-L','.','-l','static=controls','-o','libcl_ffi.rlib',rung=3)
    flags='\x1f'.join(['-L',f'dependency={work}','--extern',f'cl_ffi={work}/libcl_ffi.rlib'])
    os.environ.update(CARGO_ENCODED_RUSTFLAGS=flags,CARGO_ENCODED_RUSTDOCFLAGS=flags,
        CARGO_PROFILE_DEV_DEBUG='0',RUST_TEST_THREADS='2')
    results={}
    def traced(package,*args):
        trace=work/(package+'.trace')
        trace.unlink(missing_ok=True)
        os.environ['CL_TRACE']=str(trace)
        log=run(package,*args,cwd=path,rung=3)
        info=counts(log)
        data=trace.read_bytes()
        info['ops']=sorted(set(data))
        info['calls']=len(data)
        assert info['passed'] and info['ops']
        results[package]=info
        print(package,info,flush=True)
    for package in ['contract-lower','exact-core-eval']:
        traced(package,'cargo','test','--offline','--locked','-p',package)
    # Keep the stock test counts separate from extra coverage of rare paths.
    add_probes(lower)
    built=run('probe_build','cargo','test','--offline','--locked','-p','contract-lower',
        '--lib','--no-run','--message-format=json',cwd=path,rung=3)
    binary,=[r['executable'] for r in map(json.loads,(line for line in built.splitlines() if line.startswith('{'))) if r.get('executable') and r['target']['name']=='contract_lower']
    traced('probes',binary,'controls_probes::')
    seen=set().union(*(s['ops'] for s in results.values()))
    assert seen==set(range(1,41)),seen
    os.environ.pop('CL_TRACE')
    for op in results['probes']['ops']:
        os.environ['CL_OMIT_OP']=str(op)
        log=run('omit_'+str(op),binary,'controls_probes::',cwd=path,rung=3,refuse=True)
        assert f'blocked K operation {op}' in log
    os.environ.pop('CL_OMIT_OP')
    results['blocked_operations']=results['probes']['ops']
    return results
