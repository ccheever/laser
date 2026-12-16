"""Replace only the ported bodies in the scratch copy of active.rs."""
from pathlib import Path

def adapt(original):
    s=original.replace('Opcode, TypeKind, TypesId','Opcode, TypesId')
    def replace(first,after,body):
        nonlocal s
        a=s.index(first)
        b=s.index(after,a+len(first))
        s=s[:a]+body+'\n'+s[b:]

    replace('pub(crate) fn walk(', '#[cfg(test)]',
        Path('oracle/adapter/stage.rs').read_text()+'\n'+Path('oracle/adapter/walk.rs').read_text()+'\n'+
        s[s.index('pub(crate) fn reached('):s.index('    // Follow initializers')]+'''
    run_walk(plan,codes,2,Opcode::LoadSlot,&reached.into_iter().collect::<Vec<_>>())
        .into_iter().map(|v|v as u32).collect()
}
fn failure(code:i64)->String { k::text(|d|k::web_active_handler_error(code,d)) }
fn fragment(op:u32,id:u32,prop:u32,flags:u32,value:&str)->String {
    k::text(|d|k::web_active_script(op,id,prop,flags,value.as_bytes(),d))
}
''')
    replace('    if !(form ||','    let mut probe','''    if !k::web_active_admits_text_plan(form as u32,narrow(plan.regions.len()),k::web_clock_enabled(narrow(plan.timers.iter().count())).unwrap() as u32,
        narrow(plan.resources.len()),router(plan),narrow(plan.fetches.len()),narrow(plan.mutations.len())).unwrap() {return false;}''')
    replace('            if crate::projection::props::has_prop','        probe.node','''            let events:Vec<_>=node.handlers.iter().map(|h|plan.handler(h).event as u8).collect();
            if !k::web_active_text_events(form as u32,crate::projection::props::has_prop(plan,site,PropId::Editable) as u32,&events).unwrap(){return false;}
        }''')
    replace('    ty.kind == TypeKind::Number','/// A form','''    k::web_active_numeric(ty.kind as u32,ty.elem.map_or(u32::MAX,|id|plan.type_(id).kind as u32)).unwrap()
}
pub(crate) fn in_region(plan:&Plan,node:exact_plan::NodesRow)->bool {
    let mut parents:Vec<_>=plan.nodes.iter().map(|r|r.parent.map_or(0,|p|p.0+1)).collect();
    let mut arms:Vec<_>=plan.nodes.iter().map(|r|r.arm.is_some() as u8).collect();
    let index=narrow(parents.len());
    parents.push(node.parent.map_or(0,|p|p.0+1));
    arms.push(node.arm.is_some() as u8);
    match k::web_active_in_region(index,&parents,&arms).unwrap() {0=>false,1=>true,_=>panic!("invalid parent chain")}
}
''')
    replace('            let events = || node.handlers','            let marked = active.node','''            let events:Vec<_>=node.handlers.iter().map(|h|plan.handler(h).event as u8).collect();
            let button=events.contains(&0) && crate::projection::nodes::plan_element(plan,&node).is_ok_and(|(tag,_)|tag=="button");
            if !k::web_active_form(node.node_type as u32,button as u32,&events).unwrap(){return false;}''')
    replace('                Ok(Some((PropId::Src','                    self.bindings.insert','''                Ok(Some((prop,value)))=>{
                    let effect=k::web_active_node(node.node_type as u32,prop as u32,empty as u32).unwrap();
                    if effect<0 {census.refuse(&owner,failure(effect));continue;}
                    if effect==2 {self.empty_text.insert(site.0);}''')
    replace('        let event_shape = if form','        if let Err(why) = &event_shape','''        let shape=k::web_active_event_shape(form as u32,node.handlers.len).unwrap();
        let event_shape=if shape<0 {Err(failure(shape))} else {Ok(())};''')
    replace('        if !body.writes.is_empty()','        self.keep(plan, &slots)?;', '''        let effect=k::web_active_binding(narrow(body.writes.len()),narrow(slots.len()),
            (binding.kind==BindingKind::Prop) as u32,binding.id.into()).unwrap();
        if effect<0 {return Err(failure(effect));}
        if effect==0 {return Ok(None);}
        let prop=PropId::from_wire(binding.id).unwrap();''')
    replace('        let event = events::admit(handler.event)?;', '        let action = plan.action', '        events::admit(handler.event)?;')
    replace('        let args = match (','                let code = plan.arg','''        let kind=action.params.iter().next().map_or(u32::MAX,|p|plan.type_(plan.param(p).ty).kind as u32);
        let args=match k::web_active_parameter(handler.event as u32,handler.args.len,action.params.len,kind).unwrap() {
            0=>vec![],
            1=>{''')
    replace('                if !body.writes.is_empty()', '                    let value = body.value;', """                let param=plan.param(action.params.iter().next().unwrap());
                let name=plan.str(param.name);
                let flags=k::web_active_capture(narrow(body.writes.len()),narrow(body.staging.len()),narrow(uses()),
                    numeric(plan,param.ty) as u32,body.value.arithmetic() as u32,
                    body.value.finite_by_construction() as u32,name.as_bytes()).unwrap();
                if flags<0 {return Err(k::text(|d|k::web_active_effect_error(flags,d)));}
                checks.extend(body.checks);
                let name=(flags&2!=0).then(|| name.to_owned());
                if flags&1!=0 {""")
    replace('            (0, 1, _)','                if uses() > 1','            2=>{')
    s=s.replace("if uses() > 1 {",'if k::web_active_capture(0,0,narrow(uses()),0,0,0,b"").unwrap()==1 {')
    replace('        if !matches!(body.value, Expr::Unit)', '        let mut slots = BTreeSet::new();', '''        let verdict=k::web_active_assignment(matches!(body.value,Expr::Unit) as u32,narrow(body.writes.len())).unwrap();
        if verdict<0 {return Err(k::text(|d|k::web_active_effect_error(verdict,d)));}''')
    replace('                    let numeric = numeric(plan, d.ty)', '                    let mut reads', '''                    let guard=k::web_active_guard(numeric(plan,d.ty) as u32,body.value.arithmetic() as u32,narrow(body.temporaries.len())).unwrap();
                    if guard==0 {return None;}
                    let numeric=guard==2;''')
    s=s.replace('body.writes.iter().any(|(id, _)| guard.reads.contains(id))',
        'k::web_active_depends(&guard.reads.iter().copied().collect::<Vec<_>>(),&body.writes.iter().map(|(id,_)| *id).collect::<Vec<_>>()).unwrap()')
    s=s.replace('_ => return Err("an event handler beyond one scalar parameter".into()),','e => return Err(failure(e)),')
    replace('            if slot.persist','            self.slots.insert','''            let scalar=matches!(body.value,Expr::Number(_)|Expr::Text(_)|Expr::Bool(_));
            let e=k::web_active_keep(slot.persist as u32,scalar as u32,narrow(body.writes.len())).unwrap();
            if e<0 {return Err(failure(e));}''')
    s=s.replace('"const r=document.currentScript.parentElement;".to_string()', 'fragment(0,0,0,0,"")')
    s=s.replace('js.push_str(&format!("let s{id}={};", init.js()));','js.push_str(&fragment(1,*id,0,0,&init.js()));')
    replace('        let mut buttons = self', '        if single.is_none()', '''        let events:Vec<_>=self.handlers.iter().flat_map(|((id,_),h)|[*id,h.event as u32]).collect();
        let replay=k::web_active_cold(cold.press as u32,cold.reader as u32,cold.submit as u32,&events).unwrap();
        let single=u32::try_from(replay/4-1).ok();''')
    s=s.replace('cold.ordered()', 'replay&2!=0').replace('cold.actions()', 'replay&1!=0')
    replace('        for id in nodes {','        let compact_form = form(plan);','''        for id in nodes {
            js.push_str(&fragment(2,*id,0,self.empty_text.contains(id) as u32,""));
        }''')
    replace('            if control_node {','            let derives = ||','''            let part=if control_node {3} else if extended {5} else {4};
            let field=if extended {events::event_field(handler.event).trim_start_matches(',').to_string()} else {String::new()};
            js.push_str(&fragment(part,*node,handler.event as u32,0,&field));''')
    replace('                    if *prop == PropId::Value && settling_text','                    for id in plan.node(NodesId(*node)).bindings','''                    let flags=(settling_text && node==delivery_node) as u32 | ((compact_form as u32)<<1) | ((input as u32)<<2);
                    js.push_str(&fragment(7,*node,*prop as u32,flags,&value.js()));''')
    s=s.replace('js.push_str("})();</script>");','js.push_str(&fragment(6,0,0,0,""));')
    replace('            let temps: Vec<_> = writes', '            for value in writes', '''            let (temps,choices,bits)=stage_plan(handler,&self.slots,guards);
            let guarded=bits&1!=0;
            let trapping=bits&2!=0;
            let staged=bits&4!=0;
            let finite_writes=writes.iter().zip(&temps).zip(&choices)
                .filter(|(_,choice)|**choice&2!=0).map(|(row,_)|row);''')
    replace('            js.push_str(if extended', '            census.record(key,', '''            js.push_str(&k::text(|d| k::web_active_handler_end(*node,handler.event as u32,
                extended as u32,control_node as u32,cold.press as u32,single.is_some() as u32,cold.submit as u32,d)));''')
    replace('#[derive(Default)]\npub(crate) struct Active', '/// Whether the small script',
            Path('oracle/adapter/page.rs').read_text())
    s=s.replace('collections::{BTreeMap, BTreeSet}', 'collections::BTreeSet')
    s=s.replace('self.controls.insert(site.0, None);','assert!(self.bindings.index.get_mut().control(0,site.0).unwrap());')
    replace('                if let (Some(slot), Ok(Expr::Text(literal)))','            match self.binding', '''                if let Ok(Expr::Text(literal))=lower(plan,binding.expr).map(|body|body.value) {
                    assert!(self.bindings.index.get_mut().literal(0,4,site.0,1,literal.as_bytes()).unwrap());
                }
            }''')
    s=s.replace('Result<Option<(PropId, Expr)>, String>', 'Result<Option<(PropId, Expr, BTreeSet<u32>)>, String>')
    s=s.replace('Ok(Some((prop, body.value)))','Ok(Some((prop, body.value, slots)))')
    s=s.replace('Ok(Some((prop,value)))=>','Ok(Some((prop,value,reads)))=>')
    replace('                    if effect==2', '                    marked = true;', '''                    let handle=narrow(self.bindings.binding_values.len());
                    let deps:Vec<_>=reads.into_iter().collect();
                    assert!(self.bindings.index.get_mut().binding(0,site.0,prop as u32,handle,effect==2,&deps).unwrap());
                    self.bindings.binding_values.push(value);''')
    s=s.replace('-> Result<Handler, String>','-> Result<(Handler,BTreeSet<u32>), String>')
    s=s.replace('        Ok(Handler {','        Ok((Handler {').replace('            derives,\n        })','            derives,\n        },slots))')
    replace('                Ok(handler) if event_shape.is_ok()', '                    marked = true;', '''                Ok((handler,reads)) if event_shape.is_ok()=>{
                    let handle=narrow(self.handler_values.len());
                    let writes:Vec<_>=handler.writes.iter().map(|(id,_)| *id).collect();
                    let deps:Vec<_>=reads.into_iter().collect();
                    assert!(self.bindings.index.get_mut().handler(0,site.0,id.0,handle,&writes,&deps).unwrap());
                    self.handler_values.push(handler);''')
    s=s.replace('self.slots.insert(*id, body.value);', '''let numeric=matches!(body.value,Expr::Number(_)) as u32;
            assert!(self.bindings.index.get_mut().literal(0,3,*id,numeric,body.value.js().as_bytes()).unwrap());''')
    replace('        if self.handlers.is_empty()', '        let mut helpers =', '''        let mut page=self.bindings.index.borrow_mut();
        match page.project(0).unwrap() {
            0=>return Ok(String::new()),1=>{},_=>return Err("active page capacity".into())
        }
        let guards=self.derive_guards.as_deref().unwrap_or_default();
        let bindings:Vec<_>=projected(&mut page,1).chunks_exact(3).map(|row|{
            ((row[0],PropId::from_wire(row[1].try_into().unwrap()).unwrap()),&self.bindings.binding_values[row[2] as usize])
        }).collect();
        let handlers:Vec<_>=projected(&mut page,2).chunks_exact(3).map(|row|{
            ((row[0],row[1]),&self.handler_values[row[2] as usize])
        }).collect();
        let controls=projected(&mut page,4);''')
    s=s.replace('self.handlers.iter()', 'handlers.iter()').replace('in &self.handlers {','in &handlers {')
    s=s.replace('!self.controls.is_empty()', '!controls.is_empty()')
    s=s.replace('self.controls.len() == 1','controls.len() == 3')
    s=s.replace('self.controls.keys().next().copied()', 'controls.first().copied()')
    replace('        if bindings\n            .keys()', '            js.push_str(&crate::projection::props::image_runtime', '''        if page.image(0).unwrap() {''')
    replace('        for (id, init) in self.slots.iter()', '        let compact_form =', '''        for row in projected(&mut page,3).chunks_exact(3) {
            let id=row[0];
            census.record(format!("slot {id}"), "script");
            js.push_str(&fragment(1,id,0,0,&literal(&mut page,3,id)));
        }
        for row in projected(&mut page,6).chunks_exact(3) {
            let id=row[0];
            let empty=page.lookup(0,5,id,0).unwrap()>=0;
            js.push_str(&fragment(2,id,0,empty as u32,""));
        }''')
    s=s.replace('stage_plan(handler,&self.slots,guards)','stage_plan(handler,&mut page,guards)')
    s=s.replace('handler(0,site.0,id.0,handle,','handler(0,site.0,id.0,handler.event as u32,handle,')
    replace('        let written_control = |','        if compact_form {','')
    s=s.replace('written_control(node, handler.event)','page.managed(0,*node,handler.event as u32).unwrap()')
    replace('                let mut reads = BTreeSet::new();\n                value.slots(&mut reads);','                    value.helpers(&mut helpers);',
            '''                if page.affects(0,*delivery_node,*id,*node,*prop as u32).unwrap() {''')
    replace('            for (node, literal) in &self.controls {','                    for id in plan.node(NodesId(*node)).bindings.iter() {',
            '''            let flags=((early as u32)<<1)|((hooks.ordinary as u32)<<2)|((hooks.text_node.is_some() as u32)<<3)
                |((hooks.input_text() as u32)<<4)|((hooks.presses as u32)<<5);
            for row in controls.chunks_exact(3) {
                let node=&row[0];
                let editor=page.editor(0,*node).unwrap();
                let binding=page.lookup(0,1,*node,PropId::Value as u32).unwrap();
                let (kind,value)=if binding>=0 {
                    let value=&self.bindings.binding_values[binding as usize];''')
    replace('                    Some(format!("String({})", value.js()))','        if census.development && crate::resource::guarded',
            '''                    (2,value.js())
                } else if row[2]!=0 {
                    (1,crate::resource::quote(&literal(&mut page,4,*node)))
                } else {(0,String::new())};
                if early && !hooks.ordinary {crate::control::admission::writer();}
                js.push_str(&k::text(|d| k::web_active_control_script(0,*node,kind,flags|editor as u32,value.as_bytes(),d)));
            }
            js.push_str(&k::text(|d| k::web_active_control_script(1,hooks.text_node.unwrap_or_default(),0,flags,b"",d)));
        }''')
    # Keep all statement and label formatting in K. Lowering still owns
    # the expression spelling and the mutation of its helper collection.
    s=s.replace('fn failure(code:i64)', '''fn render(part:u32,id:u32,a:&str,b:&str)->String {
    k::text(|d| k::web_active_render(part,id,a.as_bytes(),b.as_bytes(),d))
}
fn failure(code:i64)''')
    for old,new in [
        ('format!("node:{}", site.0)','render(0,site.0,"","")'),
        ('format!("binding {}", id.0)','render(1,id.0,"","")'),
        ('format!("handler {}", id.0)','render(2,id.0,"","")'),
        ('format!("slot {id}")','render(3,id,"","")'),
        ('format!("handler {id}")','render(2,*id,"","")'),
        ('format!("n{node}")','render(4,node,"","")'),
        ('format!("n{node}.onclick")','render(5,node,"","")'),
        ('format!("if(!{}){}", check.js(), refusal())','render(9,0,&check.js(),&refusal())'),
        ('format!("finite({value},{});", crate::resource::quote(name))','render(11,0,value,&crate::resource::quote(name))'),
        ('format!("var p0={};", argument.value.js())','render(12,0,&argument.value.js(),"")'),
        ('format!("const {temp}={};", value.js())','render(13,0,temp,&value.js())'),
        ('format!("function d{id}(){{")','render(14,narrow(id),"","")'),
        ('format!("}}d{id}();")','render(15,narrow(id),"","")')]:
        assert old in s, old
        s=s.replace(old,new)
    for pos,key in [(10,'try{'),(16,"r.exact.verdict='Accepted';"),
                    (20,"r.exact={verdict:'Accepted',deliveries:[],work:[],cancelled:[]};"),
                    (21,'drain();'),(22,'const hidden=false;')]:
        old=f'js.push_str("{key}");'
        assert old in s
        s=s.replace(old,f'js.push_str(&render({pos},0,"",""));')
    replace('                    format!(\n                        "an event handler argument:', '                })?;',
            '                    render(6,0,&crate::lowering::refusals(plan, code, why),"")')
    replace('            format!(\n                "an event handler:', '        })?;',
            '            render(7,0,&crate::lowering::refusals(plan, action.body, why),"")')
    replace('                let verdict = if census.development', '            };\n            for check in &handler.checks',
            '''                let editor=!census.development && control_node && !crate::control::admission::outside(plan);
                if editor {crate::control::admission::writer();}
                render(8,census.development as u32 | ((editor as u32)<<1),"","")''')
    replace('                let check = if values.len() == 1', '            } else if trapping {',
            '''                let mut data=Vec::new();
                let mut ends=Vec::new();
                for value in values {
                    data.extend_from_slice(value.as_bytes());
                    ends.push(narrow(data.len()));
                }
                let failure=refusal();
                js.push_str(&k::text(|d|k::web_active_finite(&data,&ends,failure.as_bytes(),d)));''')
    replace('                js.push_str(&format!(\n                    "s{id}=', '            let settling_text =',
            '''                let assignment=if staged {render(18,*id,"","")} else {render(17,*id,&value.js(),"")};
                js.push_str(&assignment);
            }
            if trapping {
                js.push_str(&render(19,0,&refusal(),""));
            }''')
    assert 'format!(' not in s
    return s.replace('crate::drawing::codes(plan, &n)','drawing_codes(plan, &n)')
