"""Expose unchanged private reference functions to the vector driver only."""
import os,re,json
from pathlib import Path
src=Path(os.environ['RUST_TREE'])/'contract/syntax/src/inline'
def fn(module,name):
    s=(src/f'{module}.rs').read_text()
    start=re.search(r'(?m)^(?:pub\(super\) )?fn '+name+r'\(',s).start()
    return s[start:s.index('\n}',start)+2]
v=(src/'tests.rs').read_text()
gated=json.loads(re.search(r'let gated = crate::parse\(\s*(".*"),',v)[1])
assert gated==(Path(os.environ['group'])/'oracle/device.txt').read_text()
out=[f'#[path={json.dumps(str(src/"routes.rs"))}] mod reference;', 'use std::collections::BTreeMap;']
for module,names in [('use_node','discarded_slots renders_fill split_slot_children needs_rename computed'),('vnext','mounts arm_gate')]:
    for name in names.split():
        out.append(fn(module,name).replace('pub(super) fn','fn'))
Path('private.rs').write_text('\n'.join(out))
with open('private.rs','a') as f:
    f.write('\nuse contract_syntax::inline::{reads_device,lifted};\n')
    f.write(fn('owned','names').replace('pub(super) fn','fn')+'\n')
    f.write(fn('owned','early_states').replace('pub(super) fn','fn').replace('super::routes','routes')+'\n')

invoke=Path(os.environ['group'])/'oracle/adapter/invoke.rs'
Path('query.rs').write_text(invoke.read_text().replace("inline_ffi::cs_in_apply","inline_ffi::cs_in_query"))
main=(src.parent/'inline.rs').read_text()
vnext=(src/'vnext.rs').read_text()
with open('private.rs','a') as f:
    for name in ('with_captures','call_marked','record_constructors','is_action'):
        start=main.index('fn '+name+'(')
        f.write(main[start:main.index('\n}',start)+2].replace('calls::MARK','inline::calls::MARK')+'\n')
    for name in ('value_names','expr_mentions_free'):
        f.write(fn('use_node',name)+'\n')
    u=(src/'use_node.rs').read_text()
    f.write(u[u.index('#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]'):u.index('/// Sharing stays')].replace('pub(super) enum','enum'))
    f.write('fn is_panel(tabs:bool,attrs:&[Attr],children:&[Node])->bool{\n'+vnext[vnext.index('    fn literal('):vnext.index('    let tabs =')].replace('ctx.tabs','tabs')+'panel}\n')
with open('private.rs','a') as f:
    for name in ['untyped_leaf','ascribe_use_args']:
        start=main.index('fn '+name+'(')
        f.write(main[start:main.index('\n}',start)+2]+'\n')
with open('private.rs','a') as f:
    f.write(main[main.index("enum AttrValue"):main.index('pub fn attribute_values(')].rstrip().rsplit('\n///',1)[0]+'\n')
    start=main.index('fn map_attr_value(')
    f.write(main[start:main.index('\n}',start)+2]+'\n')
fill=v[v.index('fn an_inject_read_twice_in_one_binding_is_evaluated_once'):]
Path('fill.txt').write_text(fill.split('r#"',1)[1].split('"#',1)[0])
# Keep the exact eligibility and acceptance predicates of the private pass.
with open('private.rs','a') as f:
    i=vnext.index('!compiled.contains(&c.name)')
    j=vnext.index('\n        {',i)
    f.write('fn eligible(c:&Component,compiled:&BTreeSet<String>)->bool{!('+vnext[i:j]+')}\n')
    i=vnext.index('sub_err.is_empty()')
    j=vnext.index('\n        {',i)
    f.write('fn ready(c:&Component,sub_ex:&Expanded,sub_err:&[SyntaxError])->bool{'+vnext[i:j]+'}\n')
