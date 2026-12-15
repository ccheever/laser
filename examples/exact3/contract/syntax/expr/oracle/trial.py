"""Instrument a separate scratch build. Cargo runs the untouched adapter."""
from pathlib import Path
import re, shutil

here=Path(__file__).parent
root=Path('trial')
shutil.copytree('work/contract/syntax/src',root,dirs_exist_ok=True)
with (root/'parser.rs').open('a') as f:
    print('\npub mod probes;',file=f)
shutil.copy(here/'probes.rs',root/'parser')
names=[]
def skip(m):
    name=m[1]
    names.append(name)
    if '-> bool' in m[0]:
        default='false'
    elif name in ['canonical_html_tag','format_unit_number']:
        default='String::new()'
    elif name=='record_expression':
        default='()'
    elif name=='wrap_for_empty':
        default='each_node'
    else:
        assert '-> R<' in m[0],name
        default='Err(SyntaxError{id:"skipped",span:Span::default(),message:String::new()})'
    return m[0]+'\nif super::probes::SKIP.load(std::sync::atomic::Ordering::Relaxed){return '+default+';}\n'
for module in ['expr','enums','slate','vnext','bridge','requests']:
    path=root/'parser'/(module+'.rs')
    s=path.read_text()
    if module not in ['bridge','requests']:
        s=re.sub(r'pub\(super\) fn (\w+)\([^{}]+?\{',skip,s)
    for m in reversed(list(re.finditer(r'syntax_ffi::\w+\(',s))):
        end=m.end()
        depth=1
        while depth:
            depth+=(s[end]=='(')-(s[end]==')')
            end+=1
        s=s[:end]+'.map(super::probes::counted)'+s[end:]
    path.write_text(s)
assert names and len(names)==len(set(names))
Path('entries').write_text('\n'.join(names)+'\n')
