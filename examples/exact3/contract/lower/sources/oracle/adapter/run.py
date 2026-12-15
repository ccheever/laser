"""Replace only the selected bodies in an isolated copy of the workspace."""
from pathlib import Path
import os, re, shutil, subprocess, json
here=Path(__file__).resolve().parent
tree=Path(os.environ['RUST_TREE']).resolve()
work=Path.cwd()
overlay=work/'integration'
if overlay.exists():
    shutil.rmtree(overlay)
shutil.copytree(tree,overlay,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
lower=overlay/'contract/lower/src'
with (lower/'lib.rs').open('a') as f:
    f.write('\nmod graph;\nmod pack;\n')
for f in here.glob('*.rs'):
    code=f.read_text()
    original=lower/f.name
    if f.stem=='pack':
        code+=(here/'index.inc').read_text()
    if f.stem=='surface_signatures':
        s=original.read_text()
        code=s[s.index('/// A surface argument'):s.index('#[derive(Clone, Copy)]')]+code
    if f.stem=='fetches':
        s=original.read_text()
        code=(s[:s.index("/// Fetch's forbidden")]+s[s.index('/// A declaration, checked'):s.index("/// The parameters")]+
              s[s.index('type Signatures'):s.index('/// Where an action')]+
              code)
        code=code.replace('SourceForm, ', '').replace('Bare, Number, Quoted','Bare, Quoted').replace('paging_query_collision, paging_query_param_ok, parse_field_pointer, ','')
    if original.exists() and '#[cfg(test)]' in original.read_text():
        s=original.read_text()
        code+='\n'+s[s.index('#[cfg(test)]'):]
    original.write_text(code)
# Instrument only the disposable generated bindings. The mark is after a
# successful ABI call, and records a real test case we can execute again.
bindings=(work/'abi/sources.rs').read_text()
owners={p.stem:set(re.findall(r'cl_ffi::(cl_\w+)',p.read_text()))
        for p in here.glob('*.rs') if p.stem not in {'graph','pack'}}
# Require the complete host interface even if an adapter call is deleted.
# Four exports are called internally from other K entries.
internal={'cl_sources_checked','cl_sources_command','cl_sources_readonly','cl_sources_walk_message'}
entries={n for f in here.parents[1].glob('*.lsrk')
         for n in re.findall(r'^pub fn (cl_\w+)\(',f.read_text(),re.M)}-internal
assert entries==set.union(*owners.values())|{'cl_sources_index'}
for name in sorted(entries):
    start=bindings.index('pub fn '+name+'(')
    stop=bindings.index('\n}',start)
    fn=bindings[start:stop]
    assert fn.count('    Ok(out_ret)')==1
    before,body=fn.split('{\n',1)
    skip='''
    if std::env::var("CL_SKIP").as_deref()==Ok("ENTRY") {
        std::fs::write(std::env::var_os("CL_SKIPPED").unwrap(), "ENTRY").unwrap();
        return Ok(Default::default());
    }
'''
    mark='''
    if let Some(dir)=std::env::var_os("CL_SOURCE_TRACE") {
        let p=std::path::Path::new(&dir).join("ENTRY");
        if let Ok(mut f)=std::fs::OpenOptions::new().create_new(true).write(true).open(p) {
            use std::io::Write;
            writeln!(f,"{}\\n{}\\n{}", std::env::current_exe().unwrap().display(),
                std::thread::current().name().unwrap_or(""),std::env::current_dir().unwrap().display()).unwrap();
        }
    }
'''
    bindings=bindings[:start]+before+'{'+skip.replace('ENTRY',name)+body.replace(
        '    Ok(out_ret)',mark.replace('ENTRY',name)+'    Ok(out_ret)')+bindings[stop:]
(work/'instrumented.rs').write_text(bindings)
ffi=work/'libcl_ffi.rlib'
subprocess.run(['rustc','--crate-name','cl_ffi','--crate-type=rlib','--edition=2024',
                work/'instrumented.rs','-O','-L',work,'-lstatic=sources','-o',ffi],cwd=overlay,check=True)
flags='\x1f'.join(['-L',f'dependency={work}','--extern',f'cl_ffi={ffi}'])
env=dict(os.environ,CARGO_ENCODED_RUSTFLAGS=flags,CARGO_ENCODED_RUSTDOCFLAGS=flags,RUST_TEST_THREADS='2')
results={}
for package in ['contract-lower','exact-engine-origin','sources_adapter']:
    cmd=['cargo','test','--offline','--locked','-p',package]
    if package=='sources_adapter':
        shutil.copyfile(work/'sources_adapter.rs',overlay/'contract/lower/tests/sources_adapter.rs')
        cmd[-1:]=['contract-lower','--test','sources_adapter','--','--test-threads=1','--nocapture']
    trace=work/('trace-'+package)
    if trace.exists():shutil.rmtree(trace)
    trace.mkdir()
    env['CL_SOURCE_TRACE']=str(trace)
    log=work/(package+'.log')
    with log.open('w') as stream:
        r=subprocess.run(cmd,cwd=overlay,env=env,stdout=stream,stderr=subprocess.STDOUT)
    text=log.read_text()
    if r.returncode:
        print(text[-3500:])
        raise SystemExit(r.returncode)
    rows=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',text)
    passed,failed,ignored=[sum(map(int,col)) for col in zip(*rows)]
    assert passed>0 and failed==0
    results[package]=dict(command=' '.join(cmd),passed=passed,failed=failed,ignored=ignored)
    if package=='sources_adapter':
        reference=(work/'baseline.log').read_text()
        assert passed==len(re.findall(r'^passed (\w+)$',reference,re.M))
        def errors(log):
            return sorted(re.findall('probe-error .*',log))
        assert errors(reference) and errors(reference)==errors(text), (errors(reference),errors(text))
        results[package].update(rust_baseline=passed,errors_compared=len(errors(text)))
    calls={p.name for p in trace.iterdir()}
    results[package]['entries']=sorted(calls)
    results[package]['reached']=sorted(k for k,v in owners.items() if v & calls)
    assert calls
    print(package,results[package],flush=True)

# Require the actual entry points even when a sibling helper still runs.
required=entries
observed={p.name:p for k in results for p in (work/('trace-'+k)).iterdir()}
if missing:=required-observed.keys():
    raise ValueError(f'K entry traces missing: {sorted(missing)}')
skipped={}
for name,marker in sorted(observed.items()):
    exe,test,cwd=marker.read_text().splitlines()
    trace=work/'negative'
    if trace.exists():shutil.rmtree(trace)
    trace.mkdir()
    hit=trace/'skipped'
    fault=dict(env,CL_SOURCE_TRACE=str(trace),CL_SKIP=name,CL_SKIPPED=str(hit))
    # Run the entire traced binary. The first caller need not depend
    # on the value (for example an unused module has no rewrite).
    run=subprocess.run([exe,'--test-threads=1'],cwd=cwd,env=fault,
                       stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=120)
    (work/(name+'.skip.log')).write_bytes(run.stdout)
    assert hit.is_file() and hit.read_text()==name, (name,test,run.stdout[-300:])
    failed=re.findall(r'^test (.+?) \.\.\. FAILED$',run.stdout.decode(errors='replace'),re.M)
    if run.returncode!=101 or not failed:
        raise ValueError(f'{name} bypass did not fail a test: {run.returncode}, {run.stdout[-300:]}')
    skipped[name]=dict(test=failed[0],refused_by='test')
results['early_returns']=skipped
print('Early returns refused',len(skipped),flush=True)
(work/'integration.json').write_text(json.dumps(results))
