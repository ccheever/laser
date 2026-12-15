"""Invoke the pinned cases in an example that records public API calls."""
import re
from pathlib import Path

def example(c,stock,local):
    base=stock/'forma'
    tests=base/'tests/it'
    dest=base/'examples'
    body='#[path="../tests/it/common.rs"] mod common;\n'
    body+='mod roles {\n'+(local/'roles.rs').read_text()+'\n}\n'
    body+=(local/'packet.rs').read_text()+(local/'harvest.rs').read_text()
    reference=(c.rust/'forma/src/edit.rs').read_text()
    role=reference[reference.index('pub(crate) fn role_key'):reference.index("/// A new token's lines")]
    meta=reference[reference.index("pub(crate) fn meta_word"):reference.index("/// A token line's metadata")]
    body+='\nmod reference {\n'+role+meta+'\n}\n'
    calls=[]
    for name in ('edit','edit_params','limits_sweep'):
        s=(tests/(name+'.rs')).read_text()
        cases=re.findall(r'#\[test\]\s*fn (\w+)\(\)',s)
        s=re.sub(r'#\[test\]\s*fn ', 'pub fn ',s)
        s=re.sub(r'(?<![\w:])(?:exact_forma::)?(apply|apply_all|apply_all_with|undo)\(',r'crate::\1(',s)
        s=s.replace("exact_forma::plan(", "crate::plan(")
        body+='\nmod '+name+' {\n'+s+'\n}\n'
        for case in cases:
            calls.append(f'{name}::{case}();println!("! case {name}::{case}");')
    assert calls and len(calls)==len(set(calls))
    body+='fn main(){roles::harvest();declarations();boundaries();extra();condition_cases();\n'+'\n'.join(calls)+'\n}\n'
    c.write(dest/'edit.rs',body)
    env=dict(FORMA_ABI=str(c.abi)) if stock.name=='integrated' else {}
    return c.cargo(stock,'run','-p','exact-forma','--example','edit',env=env)
