import os, re, shutil, sys, subprocess
from pathlib import Path

here=Path(__file__).resolve().parent

def bindings(work,run):
    code=(work/'abi/expressions.rs').read_text()
    for name in re.findall(r'pub fn (cl_\w+)\(',code):
        start=code.index('    let st = unsafe { laser_'+name+'(')
        end=code.index('    Ok(out_ret)',start)
        probe=f'''    static OBS: std::sync::Once = std::sync::Once::new();
    OBS.call_once(|| {{
        if let Some(d)=std::env::var_os("CL_EXPRESSIONS_TRACE") {{
            std::fs::write(std::path::Path::new(&d).join("{name}"), "ok").unwrap();
        }}
    }});
'''
        skip=f'''    if std::env::var("CL_EXPRESSIONS_SKIP").as_deref()==Ok("{name}") {{
        return Ok(Default::default());
    }}
'''
        code=code[:start]+skip+code[start:end]+probe+code[end:]
    (work/'observed.rs').write_text(code)
    run('bindings','rustc','--edition=2021','--crate-name=cl_ffi','--crate-type=rlib','-O',
        '-L','.','-lstatic=expressions','observed.rs')

def install(lower):
    shutil.copy(here/'shape_types.rs',lower/'shape_types.rs')
    path=lower/'expr.rs'
    code=path.read_text()
    path.write_text(code[:code.index('pub fn command_args')]+(here/'commands.rs').read_text()+
                    '\n'+code[code.index('/// [`compile`] an argument'):])

def integrate(work,run):
    bindings(work,run)
    overlay=work/'adapted'
    if overlay.exists(): shutil.rmtree(overlay)
    tree=Path(os.environ['RUST_TREE']).resolve()
    shutil.copytree(tree,overlay,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    lower=overlay/'contract/lower/src'
    install(lower)
    os.environ.update(CL_EXPRESSIONS_LIB=str(work),RUSTC_WRAPPER=str(here/'wrapper.py'),
        RUST_TEST_THREADS='2',CARGO_ENCODED_RUSTDOCFLAGS='\x1f'.join(['-L','dependency='+str(work),'--extern','cl_ffi='+str(work/'libcl_ffi.rlib')]))
    def suite(package,*args):
        trace=work/('trace_'+package)
        if trace.exists(): shutil.rmtree(trace)
        trace.mkdir()
        os.environ['CL_EXPRESSIONS_TRACE']=str(trace)
        cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p',package,*args]
        result=run(package+('_width' if args else ''),*cmd,cwd=overlay)
        rows=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',result)
        passed,failed,ignored=map(sum,zip(*(map(int,r) for r in rows)))
        reached=sorted(f.name for f in trace.iterdir())
        assert passed and not failed and 'cl_declare_shapes' in reached,(package,reached)
        print(package,passed,ignored,reached,flush=True)
        return dict(command=' '.join(cmd),passed=passed,failed=failed,ignored=ignored,reached=reached)
    results={p:suite(p) for p in ['contract-lower','exact-core-eval']}
    results['width']=suite('contract-lower','--test','operand_limits','--','--ignored','--test-threads=1')
    assert results['width']['passed']==results['contract-lower']['ignored']
    return results

def bench(work,run,flags):
    import resource
    shutil.copy(here/'commands.rs',work/'commands.rs')
    shutil.copy(here.parent/'bench.rs',work/'bench.rs')
    run('bench_lib','rustc','--edition=2021','--crate-name=cl_ffi','--crate-type=rlib','-O',
        '-L','.','-lstatic=expressions','abi/expressions.rs')
    run('bench_build',*flags,'bench.rs','-L','.','--extern','cl_ffi=libcl_ffi.rlib')
    print('pair,implementation,ns_100000,peak_rss_bytes')
    for i in range(7):
        for lang in (['Rust','K'] if i%2==0 else ['K','Rust']):
            r,w=os.pipe()
            pid=os.fork()
            if not pid:
                os.close(r)
                os.dup2(w,1)
                os.execv(str(work/'bench'),['bench',lang])
            os.close(w)
            raw=os.read(r,1024)
            os.close(r)
            _,status,usage=os.wait4(pid,0)
            assert status==0
            print(i,lang,int(raw),usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024),sep=',',flush=True)
