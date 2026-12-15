"""Check for bypass at *every* generated binding, including scalar and void answers."""
from pathlib import Path
import re, os

def instrument(w):
    # A completion belongs to the raw ABI call, never to k::write or an
    # adapter that might short circuit the operation and supply its own answer.
    code=(w/'webrouting.rs').read_text()
    names=[]
    probes=[]
    def binding(m):
        name,args,body=m.groups()
        assert f'let st = unsafe {{ laser_{name}(' in body
        assert body.count('LaserError::from_status(st)?;')==1
        names.append(name)
        inputs=[]
        for arg in args.split(', '):
            if not arg: continue
            ty=arg.split(': ')[1]
            inputs.append('&mut []' if ty.startswith('&mut') else '&[]' if ty.startswith('&') else '0')
        probes.append(f'''    let _=ffi::{name}({','.join(inputs)});
    assert_eq!(HIT.swap(0,std::sync::atomic::Ordering::Relaxed),{len(names)},"missing K call {name}");''')
        body=body.replace('LaserError::from_status(st)?;',f'crate::completed("{name}",{len(names)});\n    LaserError::from_status(st)?;')
        return f'''pub fn {name}({args}) -> {body}'''
    code=re.sub(r'(?ms)^pub fn (web_\w+)\((.*?)\) -> (Result<.*?^\})',binding,code)
    assert len(names)==code.count('let st = unsafe { laser_web_')>0
    (w/'observed.rs').write_text(code)
    code=re.sub(r'(?m)^pub fn (web_\w+)\(.*?\) -> Result<\w+, LaserError> \{',
        lambda m:m[0]+'\n    if crate::SKIP.get().is_some_and(|s|s=="'+m[1]+'") {return Ok(Default::default())}',code)
    code+='''
static SKIP:std::sync::OnceLock<String>=std::sync::OnceLock::new();
static HIT:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
fn completed(_: &str, id:usize) {HIT.store(id,std::sync::atomic::Ordering::Relaxed);}
fn main(){
    if let Some(key)=std::env::args().nth(1) {SKIP.set(key).unwrap();}
'''+ '\n'.join(probes)+'\n}\n'
    (w/'boundary.rs').write_text(code)
    return names

def check(w,run,stage):
    names=instrument(w)
    run('rustc','--edition=2021','-O',w/'boundary.rs','-L',w,'-lstatic=webrouting','-o',w/'boundary')
    run(w/'boundary')
    for name in names:
        message=run(w/'boundary',name,fail=True,stderr_only=True)
        assert 'missing K call '+name in message,name
    stage['binding_bypasses_rejected']=names
