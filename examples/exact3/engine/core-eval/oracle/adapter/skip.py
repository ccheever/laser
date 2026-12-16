"""Make every generated K binding skippable at run time, in scratch only.

With CE_SKIP unset each binding calls K as before. CE_SKIP='*' makes every
binding return a successful zero without calling K; CE_SKIP=NAME does so
for that one binding. control.sh uses '*' and oracle/adapter/each.py one
name at a time (R9; audit round 3, R5).
"""
from pathlib import Path
import os, re

s=Path(os.environ['S'])
root=s/'adapter/eval'
src=(root/'lib.rs').read_text()
n=0
names=[]
for name in ('ce','redirect'):
    code=(s/'out'/f'{name}.rs').read_text()
    header=re.compile(r'(?m)^(pub fn (\w+)\([^\n]* -> Result<\w+, LaserError> \{)\n')
    found=header.findall(code)
    assert found and len(found)==len(re.findall(r'^pub fn .*LaserError>',code,re.M))
    code=header.sub(lambda m: f'{m[1]}\n    if crate::ce_skip("{m[2]}") {{ return Ok(Default::default()); }}\n',code)
    n+=len(found)
    names.extend(f[1] for f in found)
    (root/f'zero_{name}.rs').write_text(code)
    include=f'include!(concat!(env!("S"), "/out/{name}.rs"));'
    assert src.count(include)==1
    src=src.replace(include,f'include!("zero_{name}.rs");')
helper='''
#[doc(hidden)]
pub fn ce_skip(name: &str) -> bool {
    static SKIP: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    let skip = SKIP.get_or_init(|| std::env::var("CE_SKIP").unwrap_or_default());
    skip == "*" || skip == name
}
'''
(root/'lib.rs').write_text('#![allow(unused_variables,dead_code)]\n'+src+helper)
(s/'bindings.txt').write_text('\n'.join(names)+'\n')
print(n,'skippable K bindings')
