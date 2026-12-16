"""Replace functions only in a fresh, disposable copy. No changes to tests."""
from codec import generate,here
from pathlib import Path
import os,re,shutil
root=Path(os.environ['RUST_TREE'])
work=Path('work')
if not work.exists():
    shutil.copytree(root,work,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
src=work/'contract/syntax/src'
orig=root/'contract/syntax/src'
code='#![allow(dead_code,unused)]\n'+generate(True)+'\n'+(here/'invoke.rs').read_text()
code=code.replace('struct Doc(', 'pub(crate) struct Doc(').replace('trait Wire:', 'pub(crate) trait Wire:')
# Limit visibility changes to the two inherent impls, never trait methods.
code=re.sub(r'impl Doc \{.*?\n\}',lambda m:m[0].replace('    fn ','    pub(crate) fn '),code,flags=re.S)
(src/'inline_loan.rs').write_text(code)
(src/'lib.rs').write_text((orig/'lib.rs').read_text()+'\nmod inline_loan;\n')
for path in ['inline.rs','inline/owned.rs','inline/vnext.rs','inline/routes.rs','inline/use_node.rs']:
    (src/path).write_bytes((orig/path).read_bytes())

def replace(path,name,body,doc=True):
    path=src/('inline/'+path+'.rs' if path else 'inline.rs')
    text=path.read_text()
    match=re.search(r'(?m)^( *)(?:pub(?:\(.+?\))? )?fn '+name+r'(?:<.*?>)?\(',text)
    assert match,name
    lo=text.index('{',match.end())+1
    hi=text.index('\n'+match[1]+'}',lo)
    init='let mut d=crate::inline_loan::Doc::new();\n' if doc else ''
    path.write_text(text[:lo]+'\n'+init+body+text[hi:])

replace('','lifted','''let mut dst=vec![0;name.len()+11];
let n=inline_ffi::cs_lifted(name.as_bytes(),n,&mut dst).unwrap();
dst.truncate(n as usize);
String::from_utf8(dst).unwrap()''',False)
replace('','hoisted','''let mut dst=vec![0;name.len()+component.len()+1];
let n=inline_ffi::cs_hoisted(component.as_bytes(),name.as_bytes(),&mut dst).unwrap();
dst.truncate(n as usize);
String::from_utf8(dst).unwrap()''',False)
for path,name,op,arg in [
    ('','device_fact',1,'put(r)'),('','reads_device',2,'put(r)'),
    ('routes','has_settled_route_guards',7,'put(file)'),('','is_action',8,'put(ty)'),
    ('vnext','mounts',11,'list(nodes)'),('use_node','computed',12,'put(e)')]:
    replace(path,name,f'let x=d.{arg}; d.run({op},x,0,0)==1')
replace('','commands','let x=d.list(body);let y=d.text(name);d.run(5,x,y,0)==1')
replace('','attribute_values','''let x=d.put(a);
match (d.run(4,x,0,0),&a.value) {
    (0,_)=>&[],
    (1,v)=>std::slice::from_ref(v),
    (2,Expr::Ternary(c,..))=>std::slice::from_ref(c),
    (3,Expr::Call(_,args,_))=>args,
    _=>unreachable!()
}''')
replace('routes','collect_expr_idents','''let x=d.put(expr);
let y=d.list(&bound.iter().cloned().collect::<Vec<_>>());
let z=d.list(&out.iter().cloned().collect::<Vec<_>>());
let p=d.run(0,x,y,z);
*out=d.get::<Vec<String>>(p).into_iter().collect();''')
replace('routes','guard_root_resources','let x=d.put(file);let y=d.put(cond);let p=d.run(6,x,y,0);d.get(p)')
replace('routes','normalize_stack_splits','''let x=d.put(file);
let p=d.run(16,x,0,0);
file.routes=d.get(d.at(p,1));
if let Some(c)=file.components.first_mut(){c.view=d.get(d.at(d.at(d.at(p,26),0),16));}''')
replace('owned','request_reads','let x=d.put(self);let p=d.run(3,x,0,0);d.get::<Vec<String>>(p).into_iter().collect()')
replace('use_node','discarded_slots','let x=d.put(file);let p=d.run(9,x,0,0);d.get::<Vec<String>>(p).into_iter().collect()')
replace('use_node','needs_rename','''let x=d.list(nodes);
let f=d.put(file);
let names=d.list(&discarded_slots.iter().cloned().collect::<Vec<_>>());
let y=d.row(1,0,&[f,names]);
match d.run(10,x,y,parent_depth as u64){0=>Some(false),1=>Some(true),2=>None,_=>unreachable!()}''')
replace('use_node','split_slot_children','''let x=d.list(children);let p=d.run(14,x,0,0);
(d.get(d.at(p,0)),d.get::<Vec<(String,Vec<Node>)>>(d.at(p,1)).into_iter().collect())''')
replace('vnext','arm_gate','''#[cfg(test)]
ARM_GATE_ARMS.with(|count|count.set(count.get()+arms.len()));
let args=[d.put(subject),d.put(&outcome.cloned()),d.put(&span)];
let x=d.row(1,0,&args);
let y=d.list(arms);
let p=d.run(15,x,y,shown as u64);
d.get(p)''')
path=src/'inline/vnext.rs'
s=path.read_text()
start=s.index('    fn literal(')
end=s.index('    let tabs =',start)
path.write_text(s[:start]+'''    let mut d=crate::inline_loan::Doc::new();
    let y=d.list(&attrs);
    let z=d.list(children);
    let panel=d.run(13,ctx.tabs.into(),y,z)==1;
'''+s[end:])
assert (src/'inline/tests.rs').read_bytes()==(orig/'inline/tests.rs').read_bytes()
replace('routes','expand_outlets','let x=d.put(file);let y=d.list(view);let p=d.run(17,x,y,0);d.get(p)')
replace('routes','route_arm_match','let x=d.put(cond);let p=d.run(18,x,0,0);d.get(p)')
replace('routes','route_visits_expr','''let x=d.put(file);
let args=[d.put(routes),d.text(route_name)];
let y=d.row(1,0,&args);
let z=d.put(&span);
let p=d.run(19,x,y,z);d.get(p)''')
replace('routes','route_resource_lookup_expr','''let first=[d.put(visits),d.text(lifted_name)];
let rest=[d.put(&visit_id_expr),d.put(&fallback)];
let x=d.row(1,0,&first);
let y=d.row(1,0,&rest);
let z=d.put(&span);
let p=d.run(20,x,y,z);d.get(p)''')
replace('routes','zero_expr_for_type','''let args=[d.put(ty),d.put(&placeholder.cloned())];
let x=d.row(1,0,&args);
let y=d.put(file);
let z=d.put(&span);
let p=d.run(21,x,y,z);d.get(p)''')
# Remove the private builders too. Only the K outlet and visit paths remain.
p=src/'inline/routes.rs'
s=p.read_text()
for start,end in [('fn not_route_hold','/// Expand'),('fn has_outlet','pub(crate) fn normalize_stack_splits'),('fn visit_id','pub(super) fn route_arm_match'),('fn entry_route','pub(super) fn route_visits_expr')]:
    if start=='fn not_route_hold':end='pub fn expand_outlets'
    i=s.index(start)
    j=s.index(end,i)
    s=s[:i]+('/// Expand authored route outlets.\n' if start=='fn not_route_hold' else '')+s[j:]
p.write_text(s[:s.index('fn build_zero_expr')])
replace('owned','names','''let x=d.put(c);
let p=d.run(22,x,n.into(),0);
d.get::<Vec<(String,String)>>(p).into_iter().collect()''')
replace('owned','early_states','''let x=d.put(root);
let args=[d.list(owners),d.list(owned)];
let y=d.row(1,0,&args);
let z=d.list(errors);
let p=d.run(23,x,y,z);
*errors=d.get(z);
d.get::<Vec<usize>>(p).into_iter().collect()''')
replace('owned','lift','''let x=d.put(c);
let names=d.list(&owned.iter().map(|(k,v)|(k.clone(),v.clone())).collect::<Vec<_>>());
let mut pairs=Vec::new();
for (k,v) in subst {
    let args=[d.text(k),d.put(v)];
    pairs.push(d.row(0,0,&args));
}
let values=d.row(1,0,&pairs);
let states=ctx.extra_states.iter().map(|(b,_,_)|b.clone()).collect::<Vec<_>>();
let owners=ctx.extra_states.iter().map(|(_,o,_)|*o).collect::<Vec<_>>();
let args=[n.into(),names,values,d.put(&span),routed.into(),d.list(&ctx.gates),
    d.list(&states),d.list(&owners),d.list(&ctx.binders),d.list(&ctx.errors)];
let y=d.row(1,0,&args);
let plan=d.run(24,x,y,0);
let mut renamed=Subst::new(subst,ctx.records).with_value_only(value_names);
for task in d.get::<Vec<usize>>(d.at(plan,2)){
    let task=task as u64;
    if d.at(task,2)!=0 {continue;}
    let r=&c.resources[d.at(task,0) as usize];
    let (args,pages)=super::subst::subst_request(r,&mut renamed);
    let gate=r.gate.as_ref().map(|g|subst_expr(g,&mut renamed));
    let reply=d.put(&ResourceDecl{args,pages,gate,..r.clone()});
    d.reply(task,2,reply);
}
let p=d.run(25,x,y,plan);
ctx.extra_resources.extend(d.get::<Vec<ResourceDecl>>(d.at(p,3)));
ctx.extra_mutations.extend(d.get::<Vec<MutationDecl>>(d.at(p,4)));
ctx.owned.extend(d.get::<Vec<OwnedRow>>(d.at(p,5)));
ctx.errors=d.get(d.at(p,7));
d.get(d.at(p,6))''')
p=src/'inline/owned.rs'
s=p.read_text()
p.write_text(s[:s.index('/// What shows')] + s[s.index('/// Lift `c`'):])
replace('','rename_nodes','''let x=d.list(nodes);
let args=[d.list(&map.iter().map(|(k,v)|(k.clone(),v.clone())).collect::<Vec<_>>()),
          d.list(&discarded_slots.iter().cloned().collect::<Vec<_>>())];
let y=d.row(1,0,&args);
let p=d.run(29,x,y,n.into());
for task in d.get::<Vec<usize>>(d.at(p,1)){
    let task=task as u64;
    let parent=d.at(task,0);
    let slot=d.at(task,1) as usize;
    let scope=d.get::<Vec<(String,String)>>(d.at(task,2)).into_iter().collect();
    let value=renamed_locals(&d.get(d.at(parent,slot)),&scope);
    let reply=d.put(&value);
    d.reply(parent,slot,reply);
}
d.get(d.at(p,0))''')
vnext=src/'inline/vnext.rs'
s=vnext.read_text()
vnext.write_text(s[:s.rindex('#[inline(never)]',0,s.index('pub(super) fn rename_match_arms'))])
replace('','with_captures','let x=d.put(&body);let y=d.list(captures);let p=d.run(30,x,y,0);d.get(p)')
replace('','call_marked','''let x=d.put(&body);
let mut pairs=Vec::new();
for (name,(target,held,binding)) in called{
    let fields=[d.text(name),d.text(target),d.list(held),d.put(binding)];
    pairs.push(d.row(0,0,&fields));
}
let z=d.row(1,0,&pairs);
let p=d.run(30,x,0,z);d.get(p)''')
replace('','record_constructors','let x=d.put(file);let p=d.run(31,x,0,0);d.get::<Vec<String>>(p).into_iter().collect()')
replace('use_node','value_names','let x=d.put(c);let p=d.run(32,x,0,0);d.get::<Vec<String>>(p).into_iter().collect()')
replace('use_node','clock_readers','''let x=d.put(file);
let p=d.run(33,x,0,0);
let mut names=std::collections::HashMap::new();
names.insert("performanceNow","performanceNow");
for s in file.fns.iter().map(|f|&f.name).chain(file.components[0].derives.iter().map(|d|&d.name)){
    names.insert(s.as_str(),s.as_str());
}
let mut out=BTreeSet::new();
for name in d.get::<Vec<String>>(d.at(p,0)){out.insert(Reader::Call(names[name.as_str()]));}
for name in d.get::<Vec<String>>(d.at(p,1)){out.insert(Reader::Derive(names[name.as_str()]));}
out''')
replace('use_node','expr_mentions_free','let x=d.put(expr);let y=d.list(&names.iter().map(|n|n.to_string()).collect::<Vec<_>>());d.run(34,x,y,0)==1')
replace('','inline_nodes',(here/'view.rs').read_text())
p=src/'inline.rs'
s=p.read_text()
p.write_text(s[:s.index('#[inline(never)]\nfn inline_when')] + s[s.index('fn inline_nodes('):])
p=src/'inline/vnext.rs'
s=p.read_text()
i=s.rindex('#[inline(never)]',0,s.index('pub(super) fn inline_element'))
j=s.index('#[cfg(test)]\nthread_local!')
p.write_text(s[:i]+s[j:s.index('#[inline(never)]',j)])
