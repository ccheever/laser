"""Link both implementations into one private application.

Track facts in each iteration, so adding a new export or losing a path
fails the generator even when the public results still compare equal.
"""
from pathlib import Path
import re
import shutil

def prepare(src,tree,oracle,abi):
    installed=tree/"contract/types/src"
    shutil.copy(oracle/"generated.rs",src)
    shutil.copy(oracle/"fa_input.rs",src)
    for name in ['refinements/domain.rs', 'refinements/eval.rs', 'refinements/mod.rs']:
        body=(installed/name).read_text()
        (src/("other_"+name)).parent.mkdir(parents=True,exist_ok=True)
        (src/("other_"+name)).write_text(body)
    shutil.copy(oracle/"generated_probe.rs",src)
    for folder in ["refinements","other_refinements"]:
        with (src/folder/"mod.rs").open("a") as f:
            f.write('\ninclude!("../generated_probe.rs");\n')
    entries=re.findall(r"(?m)^pub fn (ct_facts_\w+)\(",abi)
    assert 0<len(entries)<64
    hooks=['pub(crate) mod k {','pub use facts_ffi::ffi::LaserError;',
           'std::thread_local!{static SEEN:std::cell::Cell<u64>=const{std::cell::Cell::new(0)};}',
           'pub fn missing()->Vec<&\'static str>{let flags=SEEN.with(|b|b.replace(0));let mut v=vec![];']
    for i,key in enumerate(entries):
        hooks.append(f'if flags&(1u64<<{i})==0{{v.push("{key}")}}')
    hooks.append('v}')
    for i,key in enumerate(entries):
        sign=next(line for line in abi.splitlines() if line.startswith("pub fn "+key+"("))
        hooks.extend([sign,f'SEEN.with(|b|b.set(b.get()|(1u64<<{i})));',
                      f'facts_ffi::ffi::{key}(p,a,b,c,d,h,dst)','}'])
    hooks.append('}')
    text=(oracle/"adapter/fa.rs").read_text()
    (src/"fa.rs").write_text(text.replace("pub(crate) use facts_ffi::ffi as k;","\n".join(hooks)))
    with (src/"lib.rs").open("a") as f:
        f.write("\nmod fa;mod fa_input;mod other_refinements;mod generated;fn main(){generated::run()}\n")
    return entries
