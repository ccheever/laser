"""Replace every generated binding with a successful zero response in scratch."""
from pathlib import Path
import os, re

s=Path(os.environ['S'])
root=s/'adapter/eval'
src=(root/'lib.rs').read_text()
n=0
for name in ('ce','redirect'):
    code=(s/'out'/f'{name}.rs').read_text()
    # Rust wrapper bodies have nested blocks. Stop at the next top-level brace.
    code,count=re.subn(r'(?ms)^(pub fn \w+\([^\n]* -> Result<\w+, LaserError> \{)\n.*?^}',
                       r'\1 Ok(Default::default()) }',code)
    assert count>0 and count==len(re.findall(r'^pub fn .*LaserError>',code,re.M))
    assert not re.search(r'^\s*let st = unsafe',code,re.M)
    n+=count
    (root/f'zero_{name}.rs').write_text(code)
    include=f'include!(concat!(env!("S"), "/out/{name}.rs"));'
    assert src.count(include)==1
    src=src.replace(include,f'include!("zero_{name}.rs");')
(root/'lib.rs').write_text('#![allow(unused_variables,dead_code)]\n'+src)
print(n,'zero-return K bindings')
