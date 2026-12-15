"""Link both implementations into one private application.

Track patterns in each iteration, so adding a new export or losing a path
fails the generator even when the public results still compare equal.
"""
from pathlib import Path
import re
import shutil

def prepare(src,tree,oracle,abi):
    installed=tree/"contract/types/src"
    shutil.copy(oracle/"generated.rs",src)
    shutil.copy(oracle/"pa_input.rs",src)
    for name in ['each.rs', 'injects.rs', 'match_arms.rs', 'owned.rs', 'persist.rs', 'properties.rs']:
        body=(installed/name).read_text()
        if name=="match_arms.rs":
            body=body[:body.index("/// Resolved kind")]+"use crate::match_arms::MatchKind;\n"+body[body.index("pub(crate) fn classify"):]
        (src/("other_"+name)).write_text(body)
    entries=re.findall(r"(?m)^pub fn (ct_patterns_\w+)\(",abi)
    assert 0<len(entries)<64
    hooks=['pub(crate) mod k {','pub use patterns_ffi::ffi::LaserError;',
           'std::thread_local!{static SEEN:std::cell::Cell<u64>=const{std::cell::Cell::new(0)};}',
           'pub fn missing()->Vec<&\'static str>{let flags=SEEN.with(|b|b.replace(0));let mut v=vec![];']
    for i,key in enumerate(entries):
        hooks.append(f'if flags&(1u64<<{i})==0{{v.push("{key}")}}')
    hooks.append('v}')
    for i,key in enumerate(entries):
        sign=next(line for line in abi.splitlines() if line.startswith("pub fn "+key+"("))
        hooks.extend([sign,f'SEEN.with(|b|b.set(b.get()|(1u64<<{i})));',
                      f'patterns_ffi::ffi::{key}(p,a,b,c,d,h,dst)','}'])
    hooks.append('}')
    text=(oracle/"adapter/pa.rs").read_text()
    (src/"pa.rs").write_text(text.replace("pub(crate) use patterns_ffi::ffi as k;","\n".join(hooks)))
    with (src/"lib.rs").open("a") as f:
        f.write("\nmod pa;mod pa_input;mod other_each;mod other_injects;mod other_match_arms;mod other_owned;mod other_persist;mod other_properties;mod generated;fn main(){generated::run()}\n")
    return entries
