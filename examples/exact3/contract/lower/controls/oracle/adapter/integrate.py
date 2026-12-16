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
    # Instrument the actual ABI calls, not the trace request. A substitute
    # returns the original Rust bytes, but cannot provide a native receipt.
    calls=[
        ('cl_controls_run','op','q','0','cl_controls_run(op, &self.data, &mut dst)'),
        ('cl_controls_accept_tokens','39','list','0','cl_controls_accept_tokens(list.as_bytes(), &mut bytes)'),
        ('cl_controls_media_accept','40','token','false',None),
        ('cl_fields_default','41','&[]','1',None),
    ]
    text=wire.read_text()
    for function,code,packet,zero,call in calls:
        i=bindings.index('{',bindings.index('pub fn '+function+'('))+1
        j=bindings.index('Ok(out_ret)',i)
        skip='super::omitted()==Some('+code+')'
        if code=='op': skip+=' && super::expected(op,q).is_some_and(|v|!v.is_empty())'
        replay='dst[..v.len()].copy_from_slice(v);return Ok(u32::try_from(v.len()).unwrap());'
        if code=='40': replay='return Ok(v[0]!=0);'
        if code=='41': replay='return Ok(u32::from(v[0]));'
        before=f"""if {skip}{{return Ok({zero});}}
        if super::substituted()==Some({code}) {{
            if let Some(v)=super::expected({code},{packet}){{{replay}}}
        }}"""
        bindings=bindings[:i]+before+bindings[i:j]+f'super::controls_trace({code});'+bindings[j:]
        if call:
            expr=('cl_ffi::' if code=='op' else '')+'ffi::'+call
            assert text.count(expr)==1,expr
            text=text.replace(expr,'cl_ffi::checked('+code+',||'+expr+')')
    text=text.replace('cl_controls_media_accept(chunks.next().unwrap_or_default())',
                      'cl_ffi::checked(40,|| cl_controls_media_accept(chunks.next().unwrap_or_default()))')
    wire.write_text(text)
    fields=lower/'fields.rs'
    default='cl_ffi::ffi::cl_fields_default()'
    fields.write_text(fields.read_text().replace(default,'cl_ffi::checked(41,||'+default+')'))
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
    with (lower/'controls_probes.rs').open('a') as f:
        f.write('''
#[test]
fn reply_growth(){
    for n in [0x7fff_ffff,0x8000_0000,0x8000_0001,0xffff_fffe,0xffff_ffff] {
        assert_eq!(crate::controls_wire::reply_capacity(n), (n*2).min(u32::MAX as usize));
    }
}
''')
    built=run('probe_build','cargo','test','--offline','--locked','-p','contract-lower',
        '--lib','--no-run','--message-format=json',cwd=path,rung=3)
    binary,=[r['executable'] for r in map(json.loads,(line for line in built.splitlines() if line.startswith('{'))) if r.get('executable') and r['target']['name']=='contract_lower']
    os.environ['CL_PUBLIC']=str(work/'public_reference.log')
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
    os.environ.pop('CL_OMIT_OP')
    refused=[]
    for op in results['probes']['ops']:
        os.environ['CL_SUBSTITUTE_OP']=str(op)
        log=run('substitute_'+str(op),binary,'controls_probes::',cwd=path,rung=3,refuse=True)
        assert f'missing K reply for op {op}' in log,op
        refused.append(op)
    os.environ.pop('CL_SUBSTITUTE_OP')
    os.environ.pop('CL_EXPECT')
    os.environ.pop('CL_PUBLIC')
    results['substituted_operations']=refused
    results['blocked_operations']=results['probes']['ops']
    return results
