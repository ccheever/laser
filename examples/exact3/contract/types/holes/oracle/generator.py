"""Link both implementations into one private application.

Track holes in each iteration, so adding a new export or losing a path
fails the generator even when the public results still compare equal.
"""
from pathlib import Path
import re
import shutil

def prepare(src,tree,oracle,abi):
    installed=tree/"contract/types/src"
    shutil.copy(oracle/"generated.rs",src)
    shutil.copy(oracle/"ho_input.rs",src)
    shutil.copy(oracle/"view.rs",src)
    shutil.copy(oracle/"generated_probe.rs",src)
    for name in ['holes.rs', 'vnext.rs']:
        body=(installed/name).read_text()
        if name=="vnext.rs":
            body=body.replace("resolve_action_ty","other_resolve_action_ty").replace("crate::holes::","crate::other_holes::")
        else:
            body=body.replace("crate::vnext::requests","crate::other_vnext::requests")
            body=body.replace("(&s, x)| (s, x.clone())","(&s, x)| (s, HoleInfo::from(x.clone()))")
            body=body.replace("sink.holes.insert(site, info);","sink.holes.insert(site, info.into());")
        (src/("other_"+name)).parent.mkdir(parents=True,exist_ok=True)
        (src/("other_"+name)).write_text(body)
    for name in ["holes","other_holes"]:
        with (src/(name+".rs")).open("a") as f:f.write('\ninclude!("generated_probe.rs");\n')
    entries=re.findall(r"(?m)^pub fn (ct_holes_\w+)\(",abi)
    assert 0<len(entries)<64
    hooks=['pub(crate) mod k {','pub use holes_ffi::ffi::LaserError;',
           'std::thread_local!{static SEEN:std::cell::Cell<u64>=const{std::cell::Cell::new(0)};}',
           'pub fn missing()->Vec<&\'static str>{let flags=SEEN.with(|b|b.replace(0));let mut v=vec![];']
    for i,key in enumerate(entries):
        hooks.append(f'if flags&(1u64<<{i})==0{{v.push("{key}")}}')
    hooks.append('v}')
    for i,key in enumerate(entries):
        sign=next(line for line in abi.splitlines() if line.startswith("pub fn "+key+"("))
        hooks.extend([sign,f'SEEN.with(|b|b.set(b.get()|(1u64<<{i})));',
                      f'holes_ffi::ffi::{key}(p,a,b,c,d,h,dst)','}'])
    hooks.append('}')
    text=(oracle/"adapter/ho.rs").read_text()
    (src/"ho.rs").write_text(text.replace("pub(crate) use holes_ffi::ffi as k;","\n".join(hooks)))
    with (src/"lib.rs").open("a") as f:
        f.write("\nmod ho;mod ho_input;mod other_holes;mod other_vnext;mod generated;fn main(){generated::run()}\n")
    return entries
