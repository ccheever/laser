"""Link both implementations into one private application.

Track components in each iteration, so adding a new export or losing a path
fails the generator even when the public results still compare equal.
"""
from pathlib import Path
import re
import shutil

def prepare(src,tree,oracle,abi):
    installed=tree/"contract/types/src"
    shutil.copy(oracle/"generated.rs",src)
    shutil.copy(oracle/"cp_input.rs",src)
    for name in ['closed.rs', 'component.rs', 'component/derives.rs', 'uses.rs']:
        body=(installed/name).read_text()
        # Keep both Scope implementations in the same binary. Only the
        # K-backed modules call the second set of frame operations.
        body=body.replace("crate::uses::dispatch","crate::other_uses::dispatch")
        for method in ["retype_written","retype","push_name"]:
            body=re.sub(r"\b"+method+r"\(", "component_"+method+"(",body)
        (src/("other_"+name)).parent.mkdir(parents=True,exist_ok=True)
        (src/("other_"+name)).write_text(body)
    entries=re.findall(r"(?m)^pub fn (ct_components_\w+)\(",abi)
    assert 0<len(entries)<64
    hooks=['pub(crate) mod k {','pub use components_ffi::ffi::LaserError;',
           'std::thread_local!{static SEEN:std::cell::Cell<u64>=const{std::cell::Cell::new(0)};}',
           'pub fn missing()->Vec<&\'static str>{let flags=SEEN.with(|b|b.replace(0));let mut v=vec![];']
    for i,key in enumerate(entries):
        hooks.append(f'if flags&(1u64<<{i})==0{{v.push("{key}")}}')
    hooks.append('v}')
    for i,key in enumerate(entries):
        sign=next(line for line in abi.splitlines() if line.startswith("pub fn "+key+"("))
        hooks.extend([sign,f'SEEN.with(|b|b.set(b.get()|(1u64<<{i})));',
                      f'components_ffi::ffi::{key}(p,a,b,c,d,h,dst)','}'])
    hooks.append('}')
    text=(oracle/"adapter/cp.rs").read_text()
    (src/"cp.rs").write_text(text.replace("pub(crate) use components_ffi::ffi as k;","\n".join(hooks)))
    with (src/"lib.rs").open("a") as f:
        f.write("\nmod cp;mod cp_input;mod other_closed;mod other_component;mod other_uses;mod generated;fn main(){generated::run()}\n")
    return entries
