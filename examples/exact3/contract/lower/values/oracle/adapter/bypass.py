"""Skip one ABI entry in a fresh process, then compare with Rust again."""
import os, re, subprocess
from pathlib import Path
here=Path(__file__).resolve().parent

def instrument(work):
    names=set()
    for p in list(here.glob('*.rs'))+[here/'install.py']:
        names.update(re.findall(r'cl_ffi::(cl_\w+)\(',p.read_text()))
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
    return sorted(names)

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
