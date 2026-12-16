"""Skip one ABI entry in a fresh process, then compare with Rust again."""
import collections, hashlib, os, re, subprocess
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

def changed_bodies(expected,installed):
    return sorted(path for path,digest in expected.items()
                  if hashlib.sha256(installed[path].encode()).hexdigest()!=digest)

def check_install(lower,tree):
    files=required_bindings()
    # This independent record covers every module the reviewed installer
    # changed, including the supporting projection and module declarations.
    expected={}
    for line in (here/'installed.sha256').read_text().splitlines():
        digest,path=line.split()
        assert path not in expected
        expected[path]=digest
    assert set(files)<=expected.keys()
    installed={path:(lower/path).read_text() for path in expected}
    errors=binding_errors(files,installed)
    if errors: raise RuntimeError(f'installed K bindings differ from manifest: {errors}')
    changed=changed_bodies(expected,installed)
    if changed: raise RuntimeError(f'installed adapter differs from reviewed source: {changed}')
    original=(tree/'contract/lower/src/values.rs').read_text()
    pattern=r'(?ms)^fn target_literal\(.*?^\}'
    body=re.search(pattern,original)[0]
    clean=installed['values.rs']
    call='cl_ffi::cl_values_target_literal(s.as_bytes()).unwrap()'
    controls={
        'retained_rust_target_literal':'',
        'discarded_k_answer':f'    let _k = {call};\n',
        'conditional_rust_fallback':f'    if s != "not-in-the-vectors" {{return {call};}}\n',
    }
    results={}
    for name,prefix in controls.items():
        mutant=body.replace('{\n','{\n'+prefix,1)
        installed['values.rs'],n=re.subn(pattern,lambda _:mutant,clean)
        assert n==1
        errors=binding_errors(files,installed)
        if prefix:
            assert not errors  # The call is present, but its result can be ignored.
        else:
            assert errors=={'values.rs':{'missing':['cl_values_target_literal'],'unexpected':[]}}
        assert changed_bodies(expected,installed)==['values.rs']
        results[name]='refused'
    installed['values.rs']=clean
    # One pair of controls per manifest entry, generated from the entry list:
    # route every call of that entry to a Rust body, then also leave a dead
    # mention of the K call that satisfies the textual check. Each must be
    # refused; the second only by the reviewed digests.
    per_entry=collections.Counter()
    for path,required in sorted(files.items()):
        for name in sorted(required):
            text=installed[path]
            routed=text.replace(f'cl_ffi::{name}(',f'rust_body::{name}(')
            assert routed!=text,(path,name)
            for label,mutant in (('routed',routed),('mentioned',routed+f'\n// cl_ffi::{name}(\n')):
                installed[path]=mutant
                errors=binding_errors(files,installed)
                if label=='routed':
                    assert errors=={path:{'missing':[name],'unexpected':[]}},(path,name,errors)
                else:
                    assert not errors,(path,name,errors)
                assert changed_bodies(expected,installed)==[path],(path,name)
                per_entry[label]+=1
            installed[path]=text
    pairs=sum(map(len,files.values()))
    assert per_entry=={'routed':pairs,'mentioned':pairs},per_entry
    results['per_entry']=dict(entries=pairs,refused=sum(per_entry.values()),controls=2*pairs)
    return sorted(set.union(*files.values())),results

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
