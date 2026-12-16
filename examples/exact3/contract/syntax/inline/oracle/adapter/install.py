"""Replace functions only in a fresh, disposable copy. No changes to tests."""
from codec import generate,here,publication
from pathlib import Path
import os,re,shutil,runpy
root=Path(os.environ['RUST_TREE'])
work=Path('work')
if not work.exists():
    shutil.copytree(root,work,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
src=work/'contract/syntax/src'
orig=root/'contract/syntax/src'
code='#![allow(dead_code,unused)]\n'+generate(True)+'\n'+(here/'invoke.rs').read_text()
code+='\nmod document {\n'+publication()+'\n}\nimpl Doc {\n    fn publish(&self,id:u64)->Expanded{document::publish(&self.0,id)}\n}\n'
code=code.replace('struct Doc(', 'pub(crate) struct Doc(').replace('trait Wire:', 'pub(crate) trait Wire:')
# Limit visibility changes to the two inherent impls, never trait methods.
code=re.sub(r'impl Doc \{.*?\n\}',lambda m:m[0].replace('    fn ','    pub(crate) fn '),code,flags=re.S)
(src/'inline_loan.rs').write_text(code+'\n'+(here/'names.rs').read_text())
runpy.run_path(str(here.parents[2]/'substitute/oracle/adapter/install.py'))
(src/'lib.rs').write_text((src/'lib.rs').read_text()+'\nmod inline_loan;\n')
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

replace('','lifted','crate::inline_loan::lifted_name(name,n)',False)
replace('','hoisted','crate::inline_loan::hoisted_name(component,name)',False)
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
match d.run(10,x,y,u64::from(u32::try_from(parent_depth).unwrap())){0=>Some(false),1=>Some(true),2=>None,_=>unreachable!()}''')
replace('use_node','split_slot_children','''let x=d.list(children);let p=d.run(14,x,0,0);
(d.get(d.at(p,0)),d.get::<Vec<(String,Vec<Node>)>>(d.at(p,1)).into_iter().collect())''')
replace('vnext','arm_gate','''#[cfg(test)]
ARM_GATE_ARMS.with(|count|count.set(count.get()+arms.len()));
let args=[d.put(subject),d.put(&outcome.cloned()),d.put(&span)];
let x=d.row(1,0,&args);
let y=d.list(arms);
let p=d.run(15,x,y,u64::from(u32::try_from(shown).unwrap()));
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
replace('owned','lift','''let d=&mut ctx.output;
let x=d.put(c);
let names=d.list(&owned.iter().map(|(k,v)|(k.clone(),v.clone())).collect::<Vec<_>>());
let mut pairs=Vec::new();
for (k,v) in subst {
    let args=[d.text(k),d.put(v)];
    pairs.push(d.row(0,0,&args));
}
let values=d.row(1,0,&pairs);
let decls=d.at(ctx.stage,0);
let args=[n.into(),names,values,d.put(&span),routed.into(),d.list(&ctx.gates),
    d.at(decls,1),d.at(decls,2),d.list(&ctx.binders),d.list(&ctx.errors)];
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
let event=d.row(0,7,&[d.at(p,3),d.at(p,4),d.at(p,5)]);
d.run(83,ctx.stage,event,0);
ctx.errors=d.get(d.at(p,7));
d.get(d.at(p,6))''',False)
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
    assert_eq!(d.run(96,task,reply,0),reply);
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
replace('','untyped_leaf','let x=d.put(e);d.run(39,x,0,0)==1')
replace('','ascribe_use_args','''let x=d.list(nodes);
let mut pairs=Vec::new();
for (c,fields) in prop_tys {
    let mut props=Vec::new();
    for (name,ty) in fields{
        let data=[d.text(name),d.put(ty)];
        props.push(d.row(0,0,&data));
    }
    let data=[d.text(c),d.row(1,0,&props)];
    pairs.push(d.row(0,0,&data));
}
let y=d.row(1,0,&pairs);
let p=d.run(40,x,y,0);
nodes.clone_from_slice(&d.get::<Vec<Node>>(p));''')
p=src/'inline/vnext.rs'
s=p.read_text()
i=s.index('        if !compiled.contains')
j=s.index('        let body =',i)
s=s[:i]+'''        let mut d=crate::inline_loan::Doc::new();
        let x=d.put(c);
        let y=d.list(&compiled.iter().cloned().collect::<Vec<_>>());
        if d.run(41,x,y,0)==0 {continue;}
'''+s[j:]
i=s.index('        if sub_err.is_empty()')
j=s.index('            ascribe_use_args',i)
s=s[:i]+'''        let y=d.put(&sub_ex.root);
        let z=d.list(&sub_err);
        if d.run(42,x,y,z)!=0 {
'''+s[j:]
p.write_text(s)
p=src/'inline.rs'
s=p.read_text()
i=s.index('    let Some(source) = file.components.first()')
j=s.index('    let mut ctx = Ctx',i)
s=s[:i]+'''    let mut d=crate::inline_loan::Doc::new();
    let x=d.put(file);
    let plan=d.run(43,x,0,0);
    let root_id=d.at(plan,0);
    if root_id==0{return (Expanded::default(),d.get(d.at(plan,1)));}
    let source=&file.components[0];
    let mut counter=0u32;
    let records=d.get::<Vec<String>>(d.at(plan,2)).into_iter().collect();
    let discarded_slots=d.get::<Vec<String>>(d.at(plan,3)).into_iter().collect();
    let bodies=d.put(body_instances);
    let exclusions=d.put(&excluded.map(|set|set.iter().cloned().collect::<Vec<_>>()));
    let stage=d.run(82,plan,bodies,exclusions);
'''+s[j:]
s=s.replace('        component_index,','        stage, output:&mut d,')
i=s.index('        instances: vec![Instance {')
j=s.index('        }],',i)+len('        }],')
s=s[:i]+s[j:]
i=s.index('        region_instances: BTreeMap::new(),')
j=s.index('        route_entry:',i)
s=s[:i]+s[j:]
i=s.index('    region_instances: BTreeMap<u32, u32>,')
j=s.index('    route_entry:',i)
s=s[:i]+s[j:]
s=s.replace("    component_index: HashMap<&'a str, usize>,","    output: &'a mut crate::inline_loan::Doc, stage:u64,")
s=s.replace('    instances: Vec<Instance>,','')
i=s.index('    root.view = view;')
j=s.index('    calls::resolve(',i)
s=s[:i]+'''    let d=ctx.output;
    let decls=d.at(stage,0);
    let traversal=d.at(stage,1);
    let nodes=d.list(&view);
    d.reply(decls,0,nodes);
    let reply=d.run(44,root_id,decls,0);
    assert_eq!(d.at(reply,0),root_id);
    let mut actions=d.get::<Vec<Action>>(d.at(root_id,10));
    let mut curried=d.get(d.at(traversal,2));
    calls::resolve(&mut actions,&records,file,&mut curried,&mut ctx.errors);
    let resolved=d.list(&actions);
    let retained=d.put(&curried);
    d.reply(root_id,10,resolved);
    d.reply(traversal,2,retained);
    let errors=d.list(&ctx.errors);
    if std::env::var_os("CS_INLINE_SKIP_EXPANSION").is_some(){return (Expanded::default(),d.get(errors));}
    let expanded=d.run(80,reply,traversal,errors);
    (d.publish(expanded),d.get(errors))
'''+s[s.index('\n}',j):]
s=s.replace('    compiled_sites: Option<&BTreeSet<(String, crate::Span)>>,\n) -> (Expanded,', '    compiled_sites: Option<&BTreeSet<(String, crate::Span)>>,\n    body_instances:&BTreeMap<String,Vec<Instance>>, excluded:Option<&BTreeSet<String>>,\n) -> (Expanded,')
s=s.replace('Some(compiled), sites);\n    expanded.body_instances = body_instances;', 'Some(compiled), sites,&body_instances,None);')
s=s.replace('    expanded.unexpanded = unexpanded.clone();','')
s=s.replace('typed_props, compiled, None);','typed_props, compiled, None,&BTreeMap::new(),compiled);')
p.write_text(s)
p=src/'inline/use_node.rs'
s=p.read_text()
s=s[:s.index('    if ctx.depth > 32')] + (here/'prepare.rs').read_text()+s[s.index('    // Resolve derives'):]
s=s[:s.index('/// Refuse a use')] + s[s.index('/// A component use'):]
s=s[:s.index('#[cold]\n#[inline(never)]\nfn refuse_missing_props')] + s[s.index('#[inline(never)]\nfn split_slot_children'):]
p.write_text(s)
replace('vnext','inline_non_compiled_body_uses',(here/'bodies.rs').read_text())
replace('use_node','share_instance_props',(here/'share.rs').read_text())
p=src/'inline/use_node.rs'
s=p.read_text()
p.write_text(s[:s.index('/// Sharing stays')]+s[s.index('// The least fixed point'):])
p=src/'inline/use_node.rs'
s=p.read_text()
i=s.index('    // Resolve derives')
s=s[:i]+(here/'cache.rs').read_text()+s[s.index('    // Visit-owned resources'):]
i=s.index('    // Visit-owned resources')
j=s.index('    // Inlining can read',i)
s=s[:i]+(here/'visits.rs').read_text()+(here/'finish.rs').read_text()+s[j:]
i=s.index('    let mut body = body?;')
j=s.index('\n}',i)
s=s[:i]+'''    let body=body?;
    let mut d=crate::inline_loan::Doc::new();
    let x=d.put(ctx.file);
    let y=d.list(&body);
    let visit=ctx.route_entry.as_ref().map_or(0,|v|{
        let fields=[d.text(&v.route),d.text(&v.entry),v.parent_instance.into(),u64::from(u32::try_from(v.depth).unwrap())];
        d.row(0,0,&fields)
    });
    let z=d.row(0,0,&[visit,ctx.instance.into(),u64::from(u32::try_from(ctx.gates.len()).unwrap())]);
    let p=d.run(76,x,y,z);
    Ok(d.get(p))'''+s[j:]
p.write_text(s)
p=src/'inline.rs'
s=p.read_text()
i=s.index('    /// First-declared component index')
j=s.index('    /// Per-component cached',i)
s=s[:i]+"    output:&'a mut crate::inline_loan::Doc, stage:u64, frames:u64, source_file:u64,\n"+s[j:]
i=s.index('    depth: u32,',s.index("struct Ctx<'a>"))
s=s[:i]+s[s.index('    /// Emitted view/',i):]
i=s.index('    /// Provided bindings')
s=s[:i]+s[s.index('    /// The region arms',i):]
i=s.index('    /// The instantiation whose')
s=s[:i]+s[s.index('    capture_callers: bool,',i):]
i=s.index("/// A `slot` component's fill")
s=s[:i]+(here/'frame.rs').read_text()+s[s.index("impl Ctx<'_>",i):]
s=s.replace('stage, output:&mut d,','stage, frames:0, source_file:x, output:&mut d,')
i=s.index('        depth: 0,')
s=s[:i]+s[s.index('        site_depth: 0,',i):]
s=s.replace('        provides: Vec::new(),\n        fill: None,','').replace('        instance: 0,\n        capture_callers,','        capture_callers,')
i=s.index('    for b in &source.provides')
s=s[:i]+'''    let providers=source.provides.iter().map(|b|(b.name.clone(),subst_expr(&b.expr,&mut subst))).collect::<Vec<_>>();
    let root_name=ctx.output.at(root_id,0);
    let values=ctx.output.list(&providers);
    ctx.frames=ctx.output.run(85,root_name,values,0);
'''+s[s.index('    // Expand declarative',i):]
p.write_text(s)
replace('','inline_fill','''let d=&mut ctx.output;
let fields=[d.put(&slot_name.map(str::to_owned)),d.put(&span)];
let site=d.row(0,0,&fields);
let errors=d.list(&ctx.errors);
let id=d.run(87,ctx.frames,site,errors);
ctx.errors=d.get(errors);
if id!=0 {
    let nodes=d.get::<Vec<Node>>(id);
    out.extend(ctx.nested(&nodes)?);
}
Ok(())''',False)
p=src/'inline/use_node.rs'
s=p.read_text().replace('fill: Option<Rc<Fill>>','fill: u64').replace('ctx.instance.into()','ctx.caller().into()')
i=s.index('    let outer_fill =')
s=s[:i]+'''    let output=&mut ctx.output;
    let args=[output.text(name),prepared.instance.into(),output.list(&prepared.provides),prepared.fill,
        output.list(&prepared.subst.into_iter().collect::<Vec<_>>()),
        output.list(&prepared.value_only.into_iter().collect::<Vec<_>>()),
        output.list(&prepared.resources.into_iter().collect::<Vec<_>>())];
    let call=output.row(0,0,&args);
    output.run(86,ctx.frames,call,0);
    let body=ctx.nested(&prepared.view);
'''+s[s.index('    let body=body?;',i):]
p.write_text(s)
replace('','component_actions','''let x=d.put(self);
let pairs=d.run(81,x,0,0);
let indices=d.fields(pairs).iter().map(|&p|(d.at(p,0) as usize,d.at(p,1) as usize)).collect::<Vec<_>>();
indices.into_iter().map(move |(i,j)|(&self.instances[i],self.root.actions[j].name.as_str()))''')

# Attribute successful substitute calls to the current unmodified test.
p=src/'su_codec.rs'
s=p.read_text()
assert s.count('return d;')>=2
spot=s.index('return d;',s.index('su::cs_su_run('))
p.write_text(s[:spot]+'crate::inline_loan::trace(100+self.p[5]);'+s[spot:])
p=src/'inline.rs'
s=p.read_text()
p.write_text(s[:s.index('    /// A fresh region tag.')]+s[s.index('    fn refuse(&mut self,'):])

# Route fallback generation uses the scope group's K implementation.
# Only the sibling screen parse remains a callback.
scope=here.parents[2]/'scope/oracle/adapter'
wire=runpy.run_path(str(scope/'install.py'))['wire']
(src/'sc_bridge.rs').write_text(wire()+'\nuse inline_ffi as scope_ffi;\n'+(scope/'notfound_bridge.rs').read_text())
with (src/'lib.rs').open('a') as f:f.write('\nmod sc_bridge;\n')
text=(orig/'notfound.rs').read_text()
tests=text[text.index('#[cfg(test)]'):] if '#[cfg(test)]' in text else ''
(src/'notfound.rs').write_text((scope/'notfound.rs').read_text()+'\n'+tests)

# The compiled prop table and the body instance map are K results.
p=src/'inline.rs'
s=p.read_text()
i=s.index('    let prop_tys: BTreeMap')
j=s.index('    let (body_instances, body_errors)',i)
s=s[:i]+'''    let mut d=crate::inline_loan::Doc::new();
    let x=d.put(&called);
    let y=d.list(&compiled.iter().cloned().collect::<Vec<_>>());
    let types=d.run(45,x,y,0);
    let prop_tys=d.fields(types).iter().map(|&pair|{
        let props=d.get::<Vec<Param>>(d.at(pair,1));
        (d.get(d.at(pair,0)),props.into_iter().map(|p|(p.name,p.ty)).collect())
    }).collect();
'''+s[j:]
p.write_text(s)

p=src/'inline.rs'
s=p.read_text()
s=re.sub(r'(?m)^ +(?:resolved_derives_cache|clock_readers):.*\n','',s)
p.write_text(s)

p=src/'inline/use_node.rs'
s=p.read_text().replace("    ctx: &Ctx<'_>,","    ctx: &mut Ctx<'_>,")
for name in ('split_slot_children','computed','needs_rename','clock_readers','expr_mentions_free'):
    s=s.replace('fn '+name+'(', 'pub(super) fn '+name+'(')
p.write_text(s)
p=src/'inline.rs'
with p.open('a') as f:
    f.write("""
#[cfg(test)]
mod loan_checks {
    use super::*;
    use crate::{inline,Span,parse,BinOp};
    use super::routes as reference;
    use super::owned::{names,early_states};
    use super::use_node::{computed,needs_rename,discarded_slots,split_slot_children,clock_readers,expr_mentions_free};
"""+(here/'probe.rs').read_text()+"""
    #[test]
    #[ignore]
    fn compare_sites(){
        assert_eq!(site_probe(),std::fs::read_to_string(concat!(env!("here"),"/site-stock")).unwrap());
    }
    #[test]
    #[ignore]
    fn compare_entries(){
        let expected=std::fs::read_to_string(concat!(env!("here"),"/entry-stock")).unwrap();
        assert_eq!(entry_probe(),expected);
    }
}
""")
