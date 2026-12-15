"""Observe the reference's ordered declaration, inference and publication steps."""
def observe(src):
    p=src/"component.rs"
    s=p.read_text()
    for name in ["refine_element_handlers","share_captures","untyped_capture","handed_on","hides_fn","state_scope","revisit_initializers"]:
        s=s.replace("fn "+name,"pub(crate) fn "+name)
    s=s.replace("use super::{","use crate::harvest::{component_cases as log,input,record};\nuse super::{",1)
    lo=s.index("pub(crate) fn check_component_expanded")
    hi=s.index("impl Scope {",lo)
    before=s[:lo];after=s[hi:];s=s[lo:hi]
    def patch(a,b,n=1):
        nonlocal s
        assert s.count(a)==n,(a,s.count(a))
        s=s.replace(a,b)
    patch("let owners = expansion.owners;",'''let owners=expansion.owners;
    let mut schedule=vec![];
    let mut emit=|op:usize,i:usize|schedule.push(i*32+op);
    let mut doubles=vec![];
    emit(1,0);''')
    patch("for (name, span) in c","for (index,(name, span)) in c")
    patch(".chain(c.actions.iter().map(|a| (&a.name, a.span)))",".chain(c.actions.iter().map(|a| (&a.name, a.span))).enumerate()")
    patch("seen.insert(name.clone(), span) {","seen.insert(name.clone(), (index,span)) {let (prior,first)=first;doubles.extend([index,prior]);")
    patch("for p in &c.props {",'''log::duplicates(c,&doubles);
    for (i,p) in c.props.iter().enumerate(){emit(2,i);''')
    patch("for p in &c.injects {","for (i,p)in c.injects.iter().enumerate(){emit(3,i);")
    # First resource iteration publishes types. The second saves the
    # argument types inferred before writes.
    assert s.count("for r in &c.resources {")==2
    for op in [4,14]:
        s=s.replace("for r in &c.resources {","for (i,r) in c.resources.iter().enumerate(){emit("+str(op)+",i);",1)
    patch("for m in &c.mutations {","for (i,m)in c.mutations.iter().enumerate(){emit(5,i);")
    patch("let mut scope = state_scope(c, &ct);","emit(6,0);let mut scope = state_scope(c, &ct);")
    patch('Ty::Record("Router".into())','emit(9,i);Ty::Record("Router".into())')
    patch("                Ty::Unknown\n            } else if let Some(e)", "                emit(8,i);Ty::Unknown\n            } else if let Some(e)")
    patch("initializer_scope(c, i, &scope, shapes) {","initializer_scope(c, i, &scope, shapes) {emit(7,i);")
    patch("sink.keep(state_type(s, &scope, shapes))","emit(7,i);sink.keep(state_type(s, &scope, shapes))")
    patch("let mut params = Vec::new();","emit(10,ai);let mut params = Vec::new();")
    patch("ct.derives = vec!","emit(11,0);ct.derives = vec!")
    patch("for _round in 0..(c.states.len() + 2) {","emit(12,0);for _round in 0..(c.states.len() + 2) {",2)
    patch("if ct.slots.iter().all(Ty::is_complete) || !probe_writes(c, &mut ct, types) {",'''let mut flags=vec![0];flags.extend(ct.slots.iter().map(|t|t.is_complete()as u32));
        let complete=ct.slots.iter().all(Ty::is_complete);
        log::decide("probe",&flags,(!complete)as u32);
        if complete{break}
        let changed=probe_writes(c,&mut ct,types);
        log::decide("probe",&[1,changed as u32,_round as u32,c.states.len()as u32],if !changed{0}else if _round+1==c.states.len()+2{2}else{1});
        if !changed {''',2)
    patch("let after_derives =","emit(13,0);let after_derives =")
    patch("sink.keep_unit(infer_owned_state_initializers","emit(15,0);sink.keep_unit(infer_owned_state_initializers")
    patch("sink.keep_unit(refine_params_from_view","emit(16,0);sink.keep_unit(refine_params_from_view")
    patch("crate::calls::refine(c,","emit(17,0);crate::calls::refine(c,")
    patch("share_captures(c,","emit(18,0);share_captures(c,")
    patch("for (ai, e) in &miscounted {","emit(19,0);for (ai, e) in &miscounted {")
    patch("let curried = expansion.","emit(20,0);let curried = expansion.")
    patch("        scope.push(\n            a.params","        emit(21,ai);scope.push(\n            a.params")
    patch("let later_errors =","emit(22,0);let later_errors =")
    patch("let result = crate::each::answer(r, &ct.resources[i]);\n            let args","emit(23,i);let result = crate::each::answer(r, &ct.resources[i]);\n            let args")
    patch("let Some(p) = &r.placeholder else { continue };","let Some(p) = &r.placeholder else { continue };emit(24,i);")
    patch("let failed = !sink.errors.is_empty();","emit(25,0);let failed = !sink.errors.is_empty();")
    patch("for b in &c.provides {","for (i,b) in c.provides.iter().enumerate(){emit(26,i);")
    for op,key in enumerate(["check_view(&c.view","super::tasks::check_tasks(","super::tasks::sequences::check(","crate::properties::check_component_properties("],27):
        patch(key,f"emit({op},0);"+key)
    patch("\n    ct\n}","""\n    log::schedule(c,owners,shapes,&schedule);
    ct
}""")
    p.write_text(before+s+after)
    s=p.read_text()
    lo=s.index("pub(crate) fn share_captures(")
    hi=s.index("pub(crate) fn untyped_capture(",lo)
    share=s[lo:hi]
    share=share.replace("let mut typed:",'''let (x,_)=input::captures(c,ct,None);
    let mut keys=std::collections::BTreeMap::new();
    let mut index=0usize;let mut operations=Vec::<usize>::new();
    let mut typed:''').replace("typed.entry(&p.name)","keys.entry(p.name.as_str()).or_insert(index);typed.entry(&p.name)")
    share=share.replace("            }\n        }\n    }\n    for","            }index+=1;\n        }\n    }\n    index=0;\n    for",1)
    share=share.replace("if let Some(u) = typed.get",'''if let Some(&source)=keys.get(p.name.as_str()){operations.extend([index,source]);}index+=1;
            if let Some(u) = typed.get''')
    share=share.replace('\n}\n','''\n    record("captures",&x.p,&x.a,"","","",0,&operations.iter().flat_map(|&i|(i as u32).to_le_bytes()).collect::<Vec<_>>());
}
''',1)
    s=s[:lo]+share+s[hi:]
    s=s.replace('if i > 0 && root && ct.slots[i] != Ty::Unknown {','''let retry=i>0&&root&&ct.slots[i]!=Ty::Unknown;
        log::decide("state",&[3,i as u32,(!root)as u32,input::tag(&ct.slots[i])],retry as u32);
        if retry {''')
    lo=s.index("pub(crate) fn revisit_initializers(")
    hi=s.index("pub(crate) fn state_type(",lo)
    sub=s[lo:hi].replace('sink.push(TypeError {','let e=TypeError {').replace('                        });','''                        };
                        record("state",&[4],&state.name,&ty.to_string(),&ct.slots[i].to_string(),"",2,e.message.as_bytes());sink.push(e);''')
    s=s[:lo]+sub+s[hi:]
    # Register the two forms of late diagnostic before the sink deduplicates.
    s=s.replace('let mut said = Vec::new();','''let (late,entries)=input::captures(c,&ct,Some((failed,&miscounted)));
    let mut ops=Vec::<usize>::new();
    let mut said = Vec::new();''')
    s=s.replace('said.push(p.name.clone());','ops.push(2*entries.iter().position(|&q|q==(ai,i)).unwrap()+1);said.push(p.name.clone());')
    s=s.replace('sink.push(TypeError { id: "type-cannot-infer", message: format!("cannot infer the type of parameter','ops.push(2*entries.iter().position(|&q|q==(ai,i)).unwrap());sink.push(TypeError { id: "type-cannot-infer", message: format!("cannot infer the type of parameter')
    s=s.replace('log::schedule(c,owners,shapes,&schedule);','''record("captures",&late.p,&late.a,"","","",0,&ops.iter().flat_map(|&i|(i as u32).to_le_bytes()).collect::<Vec<_>>());
    log::schedule(c,owners,shapes,&schedule);''')
    p.write_text(s)
    # Intercept the strings that the reference actually sends to
    # resolve_value. Absent parameters never call that function.
    for what,key,mode,tag in [
        ("resource `{}`","r.name","3,r.pages.is_some()as u32","4+r.pages.is_some()as u32"),
        ("mutation `{}`","m.name","4","6"),
        ("parameter `{}` of action `{}`","p.name, a.name","5,1,inferred.get(ai).and_then(|v|v.get(params.len())).is_some()as u32","9")]:
        old='format!("'+what+'", '+key+')'
        assert s.count(old)==1,old
        second='&a.name' if tag=="9" else '""'
        s=s.replace(old,'{let label='+old+';record("declare",&['+mode+'],&'+key.split(',')[0]+','+second+',"","",'+tag+',label.as_bytes());label}')
    s=s.replace("None => (inferred.get(ai))","""None => {
                    let given=inferred.get(ai).and_then(|v|v.get(params.len()));
                    record("declare",&[5,0,given.is_some()as u32],&p.name,&a.name,"","",if given.is_some(){8}else{7},&[]);
                    (inferred.get(ai))""").replace(".cloned()\n                    .unwrap_or(Ty::Unknown),",".cloned()\n                    .unwrap_or(Ty::Unknown)},",1)
    s=s.replace("let gate = if let Some(pages) = &r.pages {",'''log::decide("signature",&[5,r.pages.is_some()as u32],if r.pages.is_some(){9}else{0});
            let gate = if let Some(pages) = &r.pages {''')
    lo=s.index("if !ct.slots[i].is_complete() && !(failed")
    hi=s.index("let (late,entries)",lo)
    part=s[lo:hi].replace("sink.push(TypeError {","let failure=TypeError {").replace("            });","""            };
            record("signature",&query,&s.name,"","","",7,failure.message.as_bytes());
            sink.push(failure);
        }else{
            record("signature",&query,&s.name,"","","",0,&[]);
""")
    s=s[:lo]+'let query=[3,ct.slots[i].is_complete()as u32,failed as u32,input::tag(&ct.slots[i])];'+part+s[hi:]
    p.write_text(s)
    s=s.replace("self.push_name_at(last, name);",'''log::decide("probe",&[4,self.frames.len()as u32],last as u32);
        self.push_name_at(last,name);''')
    s=s.replace("fn retype_written(&mut self,","pub(crate) fn retype_written(&mut self,")
    s=s.replace('let first = c.props.len() + c.injects.len();','''let first = c.props.len() + c.injects.len();
        let wd=input::written(c,ct,written,self);
        let mut changed=vec![];
        log::decide("probe",&[3,c.props.len()as u32,c.injects.len()as u32],first as u32);''',1)
    s=s.replace('self.retype(first + i,','changed.extend((first as u32+i as u32).to_le_bytes());self.retype(first + i,')
    s=s.replace('        #[cfg(test)]\n        crate::scope_tests::all_slots_retyped','''        record("probe",&wd,"","","","",0,&changed);
        #[cfg(test)]
        crate::scope_tests::all_slots_retyped''')
    p.write_text(s)
