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
    from check import here
    wire=lower/'controls_wire.rs'
    after='dst.truncate(n as usize);'
    wire.write_text(wire.read_text().replace(after,after+"""
        if let Some(expected)=cl_ffi::expected(op,&self.data){
            assert_eq!(dst,expected,"differential op {op}");
        }
    """))
    for function,code,zero in [('run','op','0'),('accept_tokens','39','0'),('media_accept','40','false'),('default','41','1')]:
        prefix='cl_fields_' if function=='default' else 'cl_controls_'
        i=bindings.index('{',bindings.index('pub fn '+prefix+function+'('))+1
        skip='super::controls_trace('+code+')'
        if function=='run':
            # Leave intermediate requests alone. Omit a call with a nonempty Rust reply.
            skip+=' && super::expected(op,q).is_some_and(|v|!v.is_empty())'
        bindings=bindings[:i]+'if '+skip+'{return Ok('+zero+');}'+bindings[i:]
    bindings+=(here/'adapter/witness.rs').read_text()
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
    os.environ['CL_EXPECT']=str(here/'vectors.tsv')
    traced('probes',binary,'controls_probes::')
    seen=set().union(*(s['ops'] for s in results.values()))
    assert seen==set(range(1,42)),seen
    os.environ.pop('CL_TRACE')
    assert set(results['probes']['ops'])==set(range(1,42))
    for op in results['probes']['ops']:
        os.environ['CL_OMIT_OP']=str(op)
        log=run('omit_'+str(op),binary,'controls_probes::',cwd=path,rung=3,refuse=True)
        if op<=38: assert f'differential op {op}' in log
        else: assert 'public_contract' in log and 'assertion' in log
    os.environ.pop('CL_EXPECT')
    os.environ.pop('CL_OMIT_OP')
    results['blocked_operations']=results['probes']['ops']
    return results
