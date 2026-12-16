import os,sys,re,shutil,json,subprocess
from pathlib import Path
from .install import install,here,probes

def observe(work,body):
    code=(work/'abi/attributes.rs').read_text()
    entries=re.findall(r'@export_abi\s+pub fn (\w+)',body)
    for name in entries:
        fn=code.index('pub fn '+name+'(')
        start=code.index('    let st = unsafe',fn)
        end=code.index('    Ok(out_ret)',start)
        code=code[:start]+f'''
    if std::env::var("CL_ATTR_SKIP").as_deref()==Ok("{name}") {{
        return Ok(Default::default())
    }}
'''+code[start:end]+f'''
    static HIT: std::sync::Once = std::sync::Once::new();
    HIT.call_once(|| {{
        if let Some(dir)=std::env::var_os("CL_ATTR_TRACE") {{
            std::fs::write(std::path::Path::new(&dir).join("{name}"),"ok").unwrap();
        }}
    }});
'''+code[end:]
    (work/'observed.rs').write_text(code)
    return entries

def counts(log):
    pairs=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',log)
    passed,failed,ignored=[sum(map(int,col)) for col in zip(*pairs)]
    assert passed>0 and failed==0
    return dict(passed=passed,failed=failed,ignored=ignored)

def integrate(work,overlay,lower,run,entries,expected,*,probe_only=False):
    shutil.copytree(Path(os.environ['RUST_TREE'])/'contract/lower/src',lower,dirs_exist_ok=True)
    install(lower)
    # The scratch Plan exposes raw-body admission in the integrated build.
    # Never reuse the unmodified reference rlib for this different interface.
    os.environ['CARGO_TARGET_DIR']=str(work/'adapter-target')
    os.environ.update(RUSTC_WRAPPER=str(here/'wrapper.py'),CL_ATTRIBUTES_LIB=str(work),
        RUST_TEST_THREADS='2',CARGO_ENCODED_RUSTDOCFLAGS='\x1f'.join(['-L',f'dependency={work}','--extern',f'cl_ffi={work}/libcl_ffi.rlib']))
    trace=work/'trace'
    def reset():
        shutil.rmtree(trace,ignore_errors=True)
        trace.mkdir()
        os.environ['CL_ATTR_TRACE']=str(trace)
    def hits(): return sorted(p.name for p in trace.iterdir())
    results={}
    for package in ([] if probe_only else ['contract-lower','exact-core-eval']):
        reset()
        log=run(package,'cargo','test','--offline','--locked','--no-fail-fast','-p',package,cwd=overlay,rung=3)
        results[package]=dict(**counts(log),reached=hits())
        print(package,results[package],flush=True)
        assert hits()
        if package=='contract-lower' and results[package]['ignored']:
            reset()
            log=run('limits','cargo','test','--offline','--locked','-p',package,'--test','operand_limits','--','--ignored','--test-threads=1',cwd=overlay,rung=3)
            results['limits']=dict(**counts(log),reached=hits())
            assert results['limits']['passed']==results[package]['ignored']
    # Stock tests finish before the reference modules are available.
    for name,file in [('scroll','scroll_bounds'),('tables','tables')]:
        shutil.copyfile(Path(os.environ['RUST_TREE'])/'contract/lower/src'/(file+'.rs'),
                        lower/('original_'+name+'.rs'))
    shutil.copyfile(here.parent/'generated.rs',lower/'attribute_generated.rs')
    with (lower/'lib.rs').open('a') as f:
        for name in ['original_scroll','original_tables','attribute_generated']:
            f.write(f'\n#[cfg(test)] mod {name};\n')
    probes(lower)
    with (lower/'lib.rs').open('a') as f: f.write('\n#[cfg(test)] mod attribute_cases;\n')
    log=run('probe_build','cargo','test','--offline','--locked','-p','contract-lower','--lib',
        '--message-format=json','--no-run',cwd=overlay,rung=3)
    binary,=[j['executable'] for line in log.splitlines() if line.startswith('{')
        and (j:=json.loads(line)).get('executable') and j['target']['name']=='contract_lower']
    reset()
    generated=run('generated',binary,'attribute_generated::','--nocapture','--test-threads=1',cwd=lower.parent,rung=3)
    families={}
    for name,count,errors in re.findall(r'^ATTR_GENERATED (\w+) (\d+) (\d+)$',generated,re.M):
        assert name not in families and int(count)>=1_000_000 and 0<int(errors)<int(count)
        families[name]=dict(cases=int(count),refusals=int(errors))
    assert set(families)=={'scroll','tables'} and counts(generated)['passed']==2
    assert {e for e in entries if e.startswith(('cl_scroll_bounds','cl_tables'))}<=set(hits())
    results['generated']=dict(families=families,reached=hits())
    print('generated',families,flush=True)
    def trial(skip):
        reset()
        os.environ['CL_ATTR_SKIP']=skip
        p=subprocess.run([binary,'attribute_cases::','--nocapture','--test-threads=1'],cwd=lower.parent,
            stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        (work/('probe_'+skip+'.log')).write_text(p.stdout)
        rows=re.findall(r'^ATTR_VECTOR (.*)$',p.stdout,re.M)
        return p.returncode==0 and rows==expected.splitlines()
    assert trial('control') and hits()==sorted(entries),(hits(),entries)
    results['generated_geometry']=int(re.search(r'^ATTR_GEOMETRY (\d+)',(work/'probe_control.log').read_text(),re.M).group(1))
    assert results['generated_geometry']>=1_000_000
    accepted=[entry for entry in entries if trial(entry)]
    assert not accepted,accepted
    results['bypasses_refused']=len(entries)
    return results
