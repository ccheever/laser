"""Link both implementations into one private application.

Track calls in each iteration, so adding a new export or losing a path
fails the generator even when the public results still compare equal.
"""
from pathlib import Path
import re
import shutil

def prepare(src,tree,oracle,abi):
    installed=tree/"contract/types/src"
    for module in ("act_input","ca_input","post_input","generated"):
        shutil.copy(oracle/(module+".rs"),src)
    for path in (oracle/"adapter").glob("ca_*.rs"):
        text=path.read_text().replace("crate::actions::","crate::other_actions::")
        text=text.replace("action_captures(","ported_action_captures(")
        (src/path.name).write_text(text)
    for name in ("actions","calls","tasks","posts"):
        body=(installed/(name+".rs")).read_text()
        if name=="actions":
            body=body.replace("calls, checks,","other_calls as calls, checks,")
            assert "other_calls as calls" in body
        if name=="tasks":
            body=body.replace("pub(crate) mod sequences;",'#[path="other_seq.rs"] pub(crate) mod sequences;')
            seq=(installed/"tasks/sequences.rs").read_text()
            (src/"other_seq.rs").write_text(seq.replace("../ca_sequences","ca_sequences"))
        (src/("other_"+name+".rs")).write_text(body)
    hook=(oracle/"shadow_probe.rs").read_text()
    for name in ("actions","other_actions"):
        with (src/(name+".rs")).open("a") as f:f.write("\n"+hook)
    entries=re.findall(r"(?m)^pub fn (ct_calls_\w+)\(",abi)
    assert 0<len(entries)<64
    hooks=['pub(crate) mod k {','pub use calls_ffi::ffi::LaserError;',
           'std::thread_local!{static SEEN:std::cell::Cell<u64>=const{std::cell::Cell::new(0)};}',
           'pub fn missing()->Vec<&\'static str>{let flags=SEEN.with(|b|b.replace(0));let mut v=vec![];']
    for i,key in enumerate(entries):
        hooks.append(f'if flags&(1u64<<{i})==0{{v.push("{key}")}}')
    hooks.append('v}')
    for i,key in enumerate(entries):
        sign=next(line for line in abi.splitlines() if line.startswith("pub fn "+key+"("))
        hooks.extend([sign,f'SEEN.with(|b|b.set(b.get()|(1u64<<{i})));',
                      f'calls_ffi::ffi::{key}(p,a,b,c,d,h,dst)','}'])
    hooks.append('}')
    text=(oracle/"adapter/ca.rs").read_text()
    (src/"ca.rs").write_text(text.replace("pub(crate) use calls_ffi::ffi as k;","\n".join(hooks)))
    with (src/"lib.rs").open("a") as f:
        f.write("\nmod ca;mod ca_input;mod act_input;mod post_input;mod other_actions;mod other_calls;mod other_tasks;mod other_posts;mod generated;fn main(){generated::run()}\n")
    return entries
