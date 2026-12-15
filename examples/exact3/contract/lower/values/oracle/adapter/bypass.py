"""Skip one ABI entry in a fresh process, then compare with Rust again."""
import os, re, subprocess
from pathlib import Path
here=Path(__file__).resolve().parent

def required_bindings():
    # Freeze the audited contract separately from the installer. Removing
    # a call must never remove the corresponding runtime bypass.
    files={}
    for line in (here/'required-bindings.txt').read_text().splitlines():
        path,name=line.split()
        files.setdefault(path,set()).add(name)
    src=here.parents[1]
    exports=set()
    for file in (src/'sources.txt').read_text().splitlines():
        exports.update(re.findall(r'@export_abi\s+(?:pub )?fn (\w+)\(',(src/file).read_text()))
    # K calls these two internally, including from the Rust-facing exports.
    expected=exports-{'cl_box_literal','cl_values_words'}
    actual=set.union(*files.values())
    assert expected==actual,('binding manifest differs from K exports',expected^actual)
    return files

def binding_errors(files,installed):
    errors={}
    for path,required in files.items():
        calls=set(re.findall(r'cl_ffi::(cl_\w+)\(',installed[path]))
        if calls!=required:
            errors[path]={'missing':sorted(required-calls),'unexpected':sorted(calls-required)}
    return errors

def check_install(lower,tree):
    files=required_bindings()
    installed={file:(lower/file).read_text() for file in files}
    errors=binding_errors(files,installed)
    if errors: raise RuntimeError(f'installed K bindings differ from manifest: {errors}')
    # Reproduce the audit seed on an in-memory copy of the actual overlay.
    original=(tree/'contract/lower/src/values.rs').read_text()
    pattern=r'(?ms)^fn target_literal\(.*?^\}'
    body=re.search(pattern,original)[0]
    installed['values.rs'],n=re.subn(pattern,lambda _:body,installed['values.rs'])
    assert n==1
    assert binding_errors(files,installed)=={
        'values.rs':{'missing':['cl_values_target_literal'],'unexpected':[]}}
    return sorted(set.union(*files.values()))

def instrument(work,names):
    code=(work/'abi/values.rs').read_text()
    for name in sorted(names):
        call=f'    let st = unsafe {{ laser_{name}('
        assert code.count(call)==1,name
        code=code.replace(call,f'''    if super::skip("{name}") {{return Ok(Default::default());}}
{call}''')
    code+='''
fn skip(name:&str)->bool{
    use std::sync::{Once,OnceLock};
    static TARGET:OnceLock<String>=OnceLock::new();
    static LOG:Once=Once::new();
    if TARGET.get_or_init(||std::env::var("CL_VALUES_SKIP").unwrap_or_default())!=name{return false}
    LOG.call_once(||eprintln!("bypass {name}"));
    true
}
'''
    (work/'instrumented.rs').write_text(code)

def refusals(work,log,names):
    binary=Path(re.search(r'Running unittests src/lib.rs \(([^)]+)\)',log)[1])
    target=work/'skipped.tsv'
    expected=(work/'answers.tsv').read_bytes()
    env=dict(os.environ,CL_VALUES_VECTORS=str(target))
    env.pop('CL_VALUES_TRACE',None)
    results={}
    for name in ['control']+names:
        target.unlink(missing_ok=True)
        side=work/'skipped.tsv.bindings'
        side.unlink(missing_ok=True)
        env['CL_VALUES_SKIP']=name
        p=subprocess.run([binary,'values::values_capture::','--nocapture','--test-threads=1'],cwd=binary.parent,env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=30)
        (work/('skip_'+name+'.log')).write_text(p.stdout)
        changed=p.returncode!=0 or not target.exists() or target.read_bytes()!=expected or not side.exists() or side.read_bytes()!=(work/'answers.tsv.bindings').read_bytes()
        if name=='control':
            assert not changed,p.stdout[-500:]
            continue
        results[name]='unreached' if 'bypass '+name+'\n' not in p.stdout else ('refused' if changed else 'survived')
    (work/'skipped.log').write_text(''.join(k+' '+v+'\n' for k,v in results.items()))
    return results
