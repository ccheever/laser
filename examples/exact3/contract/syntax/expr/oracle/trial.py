"""Instrument a separate scratch build. Cargo runs the untouched adapter."""
from pathlib import Path
import os, re, shutil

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
    guard = f'let _visit = super::probes::enter("{name}");\n'
    # Negative control in the instrumented build only. Its nested expr
    # still reaches K, but the header itself is answered by stock Rust.
    if name == 'parse_view_let_header':
        stock = (Path(os.environ['RUST_TREE'])/'contract/syntax/src/parser/vnext.rs').read_text()
        start = stock.index('{',stock.index('fn parse_view_let_header('))+1
        body = stock[start:stock.index('\n    }',start)]
        guard += ('if super::probes::RUST_HEADER.load(std::sync::atomic::Ordering::Relaxed)'
                  '{return {' + body + '};}\n')
    return m[0]+guard+'\nif super::probes::SKIP.load(std::sync::atomic::Ordering::Relaxed){return '+default+';}\n'
for module in ['expr','enums','slate','vnext','bridge','requests']:
    path=root/'parser'/(module+'.rs')
    s=path.read_text()
    if module not in ['bridge','requests']:
        s=re.sub(r'pub\(super\) fn (\w+)\([^{}]+?\{',skip,s)
    for m in reversed(list(re.finditer(r'syntax_ffi::(\w+)\(',s))):
        end=m.end()
        depth=1
        while depth:
            depth+=(s[end]=='(')-(s[end]==')')
            end+=1
        fn=m[1]
        mode=s[m.end():].split(',',1)[0] if fn in ('cs_ex_parse','cs_ex_next','cs_ex_look') else '0'
        visit=f'.map(|x|super::probes::counted("{fn}",{mode},x))'
        s=s[:end]+visit+s[end:]
    path.write_text(s)
assert names and len(names)==len(set(names))
Path('entries').write_text('\n'.join(names)+'\n')
