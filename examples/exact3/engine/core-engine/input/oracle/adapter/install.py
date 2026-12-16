import os,shutil
from . import routes,shown,seams
from pathlib import Path as P

pkg=P('engine/core-engine')
def part(name):
    return P('oracle/adapter',name+'.rs').read_text()

def write(path,text):
    if not path.exists() or path.read_text()!=text:
        path.parent.mkdir(parents=True,exist_ok=True)
        path.write_text(text)

def body(text,name,new,indent='    '):
    pos=text.index('{',text.index('fn '+name+'('))+1
    end=text.index('\n'+indent+'}',pos)
    return text[:pos]+'\n'+new+text[end:]

def span(text,start,end,new,after=''):
    a=text.index(start,text.index(after))
    b=text.index(end,a)
    return text[:a]+new+'\n'+text[b:]

def submit(text):
    text=body(text,'needs_text_comparison','self.refused.0.borrow_mut().compare_text(0).unwrap()')
    text=body(text,'validate_refresh_input','''
        let result=input_k::ce_input_validate_refresh(target.is_some(),request,value.len() as u64,
            target.map_or(0,|t|t.revision),self.view.scene.snapshot().header.revision).unwrap();
        (result!=0).then(||Verdict::ALL[result as usize])''')
    text=span(text,'        if request != 0 || value.len() > 64','        let Some(id) = self.displayed','''
        let mut size=[0;2];
        let size=match input_k::ce_input_size(request,value.as_bytes().chunks(65).next().unwrap_or_default(),&mut size).unwrap(){
            0=>None,1=>Some((f32::from_bits(size[0]),f32::from_bits(size[1]))),
            _=>return Verdict::AppRefused,
        };''')
    text=span(text,'                if kind == exact_scene::NativeEvent::IntrinsicSize','            }\n            _ => Ok(Event::Shown','''
                let step=|i,ok|input_k::ce_input_admit(kind as u32,revision,target.revision,generation,
                    target.generation,self.view.key_receiver_installed,self.view.sites.hover,i,ok).unwrap();
                let mut op=step(0,false);
                if op==34 {op=step(1,self.navigable(target,kind).is_some())}
                if op==33 {
                    let leave=exact_scene::NativeEvent::LocalLeave;
                    op=step(2,self.navigable(target,leave).is_some());
                    if op==32 {
                        if let Event::Native{request,value,..}=*input {
                            return Ok(Event::Native{target,kind:leave,request,value});
                        }
                    }
                }
                if op==32 { Ok(*input) } else { Err(Verdict::ALL[op as usize]) }''')
    text=body(text,'field_observation',part('submit'))
    text=span(text,'        if !self.view.sites.submit','        let Some(id) = self.displayed','''
        let op=input_k::ce_input_submit_field(self.view.sites.submit,revision,target.revision,generation,
            target.generation,self.receiver.refused.contains(revision)).unwrap();
        if op!=32 {return Verdict::ALL[op as usize]}''','fn submit_field(')
    return seams.receiver(shown.storage(shown.patch(text,body,span,part),body,span,part))

def inputs(text):
    text=text.replace('self.log.forgotten + self.log.turns.len() as u64','self.log.next_index()')
    text=span(text,'                    let value = if crate::carried::control_type_of','                    (kind, Some(value))','''
                    let control=crate::carried::control_type_of(&self.plan,&self.view.sites,session,id);
                    let mut number=[0;1];
                    let value=match input_k::ce_input_text_control(control.as_deref().unwrap_or_default().as_bytes(),
                        text.as_bytes(),&mut number).unwrap(){
                        0=>Value::str(text),2=>Value::Number(f64::from_bits(number[0])),
                        code=>return Verdict::ALL[code as usize],
                    };''')
    text=span(text,'                let (has_handler, payload, raw_str) = {','                let input_record = Value::record',part('control'))
    text=span(text,'        if textarea {','        if let Some(dynamic) = row.and_then','')
    text=text.replace('if let Some(dynamic) = row.and_then','let dynamic=row.and_then',1)
    text=span(text,'        }) {\n            return secure(Some(&dynamic));','\n    }','''
        });
        input_k::ce_input_secure_slot(textarea,dynamic.is_some(),dynamic.as_deref().unwrap_or_default().as_bytes(),
            self.view.sites.control(site).unwrap_or_default().as_bytes()).unwrap()''')
    text=text.replace('kind == exact_scene::NativeEvent::Key && len > MAX_NATIVE_KEY_BYTES','!input_k::ce_key_payload_bound(kind as u32,len as u64).unwrap()')
    text=span(text,'fn secure(control: Option<&str>)','#[path = "input_scroll.rs"]','')
    text=span(text,'                if *request != 0 {','                let session = self.session.as_ref()', '''
                use exact_plan::EventKind;
                let op=input_k::ce_input_drag(*kind as u32,*request,false).unwrap();
                if op<32 {return Verdict::ALL[op as usize]}
                let event=EventKind::from_wire(op as u8).unwrap();''','kind @ (exact_scene::NativeEvent::LocalDrop')
    text=span(text,'                    if *kind == exact_scene::NativeEvent::LocalDropPreviewed','                }) else {','''
                    let op=input_k::ce_input_drag(*kind as u32,*request,true).unwrap();
                    if op<32 {return None}
                    delivery(EventKind::from_wire(op as u8)?)''')
    text=text.replace('crate::native::local_drop(', 'ce_local_drop(')
    text=body(text,'app_scheme','''
        let app=self.window.app.as_ref();
        input_k::ce_app_scheme(app.is_some(),app.map_or(0,|a|a.app_scheme()),self.window.local_app_scheme).unwrap()''')
    text=span(text,'        if const { SELECT & exact_core_plan::HOST_COMMANDS == 0 }','        self.resolve_host_commands();','''
        if !input_k::ce_take_host_commands(SELECT & exact_core_plan::HOST_COMMANDS!=0,self.view.status.in_flight()).unwrap(){
            return Vec::new()
        }''','fn take_host_commands(')
    text=text.replace('if !has_input && has_change {','if input_k::ce_input_text_kind(has_input,has_change).unwrap()==exact_plan::EventKind::Change as u32 {')
    text=span(text,'                if by_ms.is_none()', '                *by_ms = Some', '''
                let delta=by_ms.unwrap_or(0.);
                let before=session.now();
                if !input_k::ce_input_clock(by_ms.is_some(),self.timing.clock.is_some(),delta.to_bits()).unwrap()
                    || session.advance(delta).is_err(){return Verdict::AppRefused}''')
    text=body(text,'take_acknowledged_host_commands','''
        if const { SELECT & exact_core_plan::HOST_COMMANDS==0 } {return Vec::new()}
        self.window.pending_host_commands.drain(Some(shown),false)''')
    text=text.replace('core::mem::take(&mut self.window.resolved_host_commands)','self.window.pending_host_commands.drain(None,false)')
    text=span(text,'        if !matches!(', '        Some((f64::NEG_INFINITY, f64::INFINITY))','''
        let scroll=matches!(self.view.sites.site(session.core(),id),Some((Kind::Scroll,_)));
        let windows=SELECT & exact_core_plan::WINDOWS!=0;
        match input_k::ce_scroll_quiet_interval(scroll,session.handler(id,exact_plan::EventKind::Scroll).is_some(),
            windows,windows && session.window_position(id).is_some()).unwrap(){
            0=>return None,1=>return session.window_quiet_interval(id),_=>{}
        }''','fn scroll_quiet_interval(')
    text=span(text,'        if !is_image {','        if session.set_intrinsic_size','''
        let (w,h)=size.unwrap_or_default();
        let verdict=input_k::ce_set_image_intrinsic(true,true,is_image,size.is_some(),w.to_bits(),h.to_bits()).unwrap();
        if verdict!=0 {return Verdict::ALL[verdict as usize]}''','fn set_image_intrinsic(')
    for name,field in [('field_policy','sites.field_policy'),('field_submit','sites.submit'),('key_receiver','key_receiver_installed'),('hover_receiver','sites.hover')]:
        text=body(text,'install_'+name,f'self.view.{field}=input_k::ce_install_{name}(0).unwrap()!=0;')
    text=body(text,'live_alert_target','''
        let scene=self.view.scene.snapshot();
        let item=scene.item(target.node);
        input_k::ce_live_alert_target(item.is_some(),target.generation,item.map_or(0,|i|i.node.generation)).unwrap()''')
    return routes.commit(routes.patch(text,body,span,part),body,span,part).replace('exact_scene::parse_reorder_drop_payload(value)','ce_reorder_parse(value)')+'\n'+part('local')+'\n'+P('../fields/oracle/adapter/zero.rs').read_text()

def install(rust,tree,abi):
    if not tree.is_dir():
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target','.lake'))
    dep=tree/pkg/'input-k'
    write(dep/'Cargo.toml','[package]\nname="input-k"\nversion="0.1.0"\nedition="2021"\n[lib]\npath="lib.rs"\n')
    write(dep/'lib.rs',(abi/'input.rs').read_text()+'\npub mod holds {\n'+(abi/'holds.rs').read_text()+'\n}\npub mod commands {\n'+(abi/'commands.rs').read_text()+'\n}\npub mod storage {\n'+(abi/'storage.rs').read_text()+'\n}\n')
    os.environ['INPUT_ABI']=str(abi)
    write(dep/'build.rs','''fn main(){
        println!("cargo:rustc-link-search=native={}",env!("INPUT_ABI"));
        println!("cargo:rustc-link-lib=static=input");
        println!("cargo:rustc-link-lib=static=holds");
        println!("cargo:rustc-link-lib=static=commands");
        println!("cargo:rustc-link-lib=static=storage");
        println!("cargo:rerun-if-changed={}/libstorage.a",env!("INPUT_ABI"));
        println!("cargo:rerun-if-changed={}/libcommands.a",env!("INPUT_ABI"));
        println!("cargo:rerun-if-changed={}/libholds.a",env!("INPUT_ABI"));
        println!("cargo:rerun-if-changed={}/libinput.a",env!("INPUT_ABI"));
    }''')
    write(tree/pkg/'Cargo.toml',(rust/pkg/'Cargo.toml').read_text().replace('[dependencies]','[dependencies]\ninput-k={path="input-k"}',1))
    lock=(rust/'Cargo.lock').read_text()
    at=lock.index('dependencies = [',lock.index('name = "exact-core-engine"'))+len('dependencies = [')
    write(tree/'Cargo.lock',lock[:at]+'\n "input-k",'+lock[at:]+'\n[[package]]\nname = "input-k"\nversion = "0.1.0"\n')
    for file,patch in [('input',inputs),('host_commands',host),('input_scroll',scroll),('reorder',reorder),('submit',submit),('gesture_commit',lambda s:part('gesture')+'\n'+s[s.index('#[cfg(test)]'):])]:
        path=pkg/'src'/(file+'.rs')
        write(tree/path,patch((rust/path).read_text()))
    for name,fn in [('state',seams.state),('publish',seams.publish),('dialogs',seams.dialogs),('publisher',seams.publisher),('covered',seams.covered)]:
        path=pkg/'src'/(name+'.rs')
        write(tree/path,seams.receiver(fn((rust/path).read_text(),body,span,part)))
    for name in ['clock_arm','lib']:
        path=pkg/'src'/(name+'.rs')
        write(tree/path,seams.receiver((rust/path).read_text()))
    path=pkg/'src/journal.rs'
    write(tree/path,(rust/path).read_text().replace('turns: &mut Vec<Turn>,','turns: &mut crate::state::TurnPool,'))
    path=pkg/'src/terminal_companion.rs'
    write(tree/path,seams.commands((rust/path).read_text()))

def reorder(text):
    text=span(text,'                t.revision != 0','\n            })','''
                let item=scene.item(t.node);
                input_k::ce_input_reorder_target(t.revision,scene.header.revision,item.is_some(),
                    t.generation,item.as_ref().map_or(0,|i|i.node.generation),
                    item.is_some_and(|i|i.node.flags & exact_scene::flag::DISABLED!=0),
                    scene.inert(t.node)).unwrap()''','fn dispatch_native_reorder_drop(')
    text=body(text,'slot_live','''
    reader.get(id).is_some() && reader.ancestor(id,|slot|{
        let row=reader.get(slot);
        let hidden=row.as_ref().is_some_and(|r|r.layout.is_some_and(|l|l.display==exact_core::style_ir::Display::None));
        let flag=|p|row.as_ref().is_some_and(|r|carried_bool(&r.properties,p)==Some(true));
        !input_k::ce_input_reorder_live(row.is_some(),hidden,flag(PropId::Disabled),flag(PropId::Inert)).unwrap()
    }).is_none()''','')
    text=body(text,'publish_reorder',part('reorder'),'')
    text=span(text,'        if target_authored_id !=','        let item_ident', '''
        let group=carried_str(&target_row.properties,PropId::ReorderGroup).unwrap_or_default();
        let source_id=match input_k::ce_input_reorder_source(target_authored_id.as_bytes(),
            p.to_list_id.as_bytes(),p.from_list_id.as_bytes(),group.as_bytes()).unwrap(){
            1=>target_id,
            2=>match self.find_unique_group_list(session,&reader,&group,&p.from_list_id){
                Some(src)=>src,None=>return Verdict::Dropped,
            },
            _=>return Verdict::Dropped,
        };''')
    text=span(text,'        let Some(current_next)','        // Record PendingDrop','''
        let next=session.list_reorder_next_key(source_id,&item_ident);
        let op=input_k::ce_dispatch_native_reorder_drop(next.is_some(),before_ident.is_some(),
            before_ident.as_ref().is_some_and(|b|session.list_reorder_has_key(target_id,b)),
            source_id==target_id,next.as_ref()==Some(&before_ident),session.list_reorder_has_key(target_id,&item_ident)).unwrap();
        if op<32 {return Verdict::ALL[op as usize]}''')
    text=text.replace('if source_id != target_id {','if op==33 {')
    text=body(text,'find_unique_group_list','''
        let mut ids=Vec::new();
        let mut flags=Vec::new();
        for row in (0..reader.len()).filter_map(|i|reader.node_at(i)){
            let slot=row.id;
            let list=self.view.sites.site(session.core(),slot).is_some_and(|(_,s)|s.node_type==NodeType::List as u8);
            let name=row.properties.owned(StringProperty::Id).ok().flatten().unwrap_or_default();
            let candidate=carried_str(&row.properties,PropId::ReorderGroup).unwrap_or_default();
            ids.push(slot);
            flags.push(input_k::ce_input_group_candidate(list,slot_live(reader,slot),name.as_bytes(),
                candidate.as_bytes(),list_id.as_bytes(),group.as_bytes()).unwrap());
        }
        let index=input_k::ce_input_unique_list(&flags).unwrap().checked_sub(1)?;
        Some(ids[index as usize])''')
    text=text.replace('format!("s:{}", p.item_key)','Self::ce_named(true,&p.item_key)').replace('format!("s:{b}")','Self::ce_named(true,b)')
    text=span(text,'        let mut did_route_change = false;', '\n    }','        self.ce_publish_action(true,target_id,changed,writes)','fn dispatch_native_reorder_drop(')
    return text.replace('exact_scene::parse_reorder_drop_payload(value)','crate::input::ce_reorder_parse(value)')

def scroll(text):
    text=text.replace('self.recorded()', 'self.log.next_index()')
    text=span(text,'            let mut leaving = Vec::new();','            if !leaving.is_empty()', """
            let key=|s:exact_core::SlotId|(u64::from(s.generation)<<32)|u64::from(s.slot);
            let held:Vec<_>=self.view.covered_headers.iter().copied().map(key).collect();
            let mut sorted=vec![0;3+held.len()];
            assert!(input_k::ce_input_coverage(&[],&held,&mut sorted).unwrap());
            let mut slots=Vec::new();
            let mut cur=Some(id);
            while let Some(slot)=cur{
                slots.push(slot);
                cur=reader.get(slot).and_then(|n|n.layout).and_then(|l|l.parent);
            }
            let path:Vec<_>=slots.iter().copied().map(key).collect();
            let mut found=vec![0;path.len()];
            let n=input_k::ce_input_covered_path(&sorted[3..],&path,&mut found).unwrap();
            let leaving:Vec<_>=found[..n as usize].iter().map(|&i|slots[i as usize]).collect();""")
    text=body(text,'list_placement','''
        let session=self.session.as_ref();
        let id=session.and_then(|s|self.view.numbers.resolve(&s.reader(),node));
        if !input_k::ce_list_placement(SELECT & exact_core_plan::WINDOWS!=0,session.is_some(),id.is_some()).unwrap(){return None}
        session?.list_placement(id?)''')
    text=body(text,'horizontal_scroll','''
        input_k::ce_horizontal_scroll(style.overflow[0] as u32,style.overflow[1] as u32,
            style.display==exact_core::style_ir::Display::Flex,
            style.flex_direction==exact_core::style_ir::FlexDirection::Row).unwrap()''')
    text=span(text,'        if const { SELECT & exact_core_plan::WINDOWS == 0 }','        for id in session.virtualized_list_slots()', '''
        let session=self.session.as_ref();
        if !input_k::ce_prepare_list_viewports(SELECT & exact_core_plan::WINDOWS!=0,session.is_some(),
            session.is_some_and(|s|self.view.status.ready(s.core()))).unwrap(){return Ok(())}
        let session=session.unwrap();''')
    text=span(text,'        let apply = |old, max|','        if const { SELECT & exact_core_plan::WINDOWS', '''
        let (tag,amount)=match motion {
            ScrollMotion::Start=>(0,0.),ScrollMotion::End=>(1,0.),
            ScrollMotion::By(by)=>(2,by),ScrollMotion::Offset(at)=>(3,at),
        };
        let apply=|old,max|input_k::ce_input_motion(tag,amount,old,max).unwrap();''')
    text=span(text,'                let mut at: f64','                let placement = native.', '''
                use exact_plan::EventKind::{Scroll,Scrollend,Reachstart,Reachend};
                let (limit,completed)=native_range.unwrap_or((0.,false));
                let actions=SELECT & exact_core_plan::SCROLL_ACTIONS!=0 &&
                    (session.handler(id,Scroll).is_some()||session.handler(id,Scrollend).is_some());
                let edges=session.handler(id,Reachstart).is_some()||session.handler(id,Reachend).is_some();
                let mut out=[0u64;1];
                let op=input_k::ce_input_window(apply(offset,maximum),maximum,limit,tag==1,native_range.is_some(),
                    actions,cfg!(exact_host_appkit),completed,edges,remeasures,&mut out).unwrap();
                let mut at=f64::from_bits(out[0]);
                let target=match op&255 {
                    1=>WindowTarget::Anchor,2=>WindowTarget::End,3=>WindowTarget::NativeClip,
                    _=>return Err(Verdict::AppRefused)
                };
                let native=(op&512!=0).then_some(ScrollPosition{offset:at,maximum:limit});
                let reaches=op&256!=0;''')
    text=text.replace('if remeasures && reaches {','if reaches {')
    text=span(text,'                    let shown = match placement','                    if shown.offset != current.offset', '''
                    let (before,after)=placement.and_then(|before|{
                        let after=self.session.as_ref()?.list_placement(id)?;
                        Some((before.shift,after.shift))
                    }).unwrap_or((0.,0.));
                    let mut row=[0;2];
                    input_k::ce_input_shift(shown.offset,shown.maximum,current.maximum,maximum,before,after,&mut row).unwrap();
                    let shown=ScrollPosition{offset:f64::from_bits(row[0]),maximum:f64::from_bits(row[1])};''')
    text=span(text,'            let padding = match style.padding','        };\n        drop(style);','''
            let padding=match style.padding[side] {exact_core::style_ir::StyleValue::Length(u)=>u,_=>0};
            let order=session.reader().child_order(id);
            let edges:Vec<_>=(0..order.len()).filter_map(|i|core.layout_output(order.get(i)?))
                .map(|child|if horizontal {child.rect.x+child.rect.width}else{child.rect.y+child.rect.height}).collect();
            input_k::ce_input_extent(origin.into(),client.into(),padding,&edges).unwrap()''')
    text=span(text,'        let next = apply(previous, maximum);','        self.view.numbers.remember_offset','''
        let mut bits=[0;1];
        if !input_k::ce_input_plain_scroll(tag,amount,previous,maximum,&mut bits).unwrap(){
            return Err(Verdict::AppRefused)
        }
        let offset=f64::from_bits(bits[0]);''')
    text=span(text,'        if const { SELECT & exact_core_plan::SCROLL_ACTIONS == 0 }','            let (key, within) = session','''
        let kind=exact_plan::EventKind::Scroll;
        let session=self.session.as_ref();
        let handler=session.and_then(|s|s.handler_row(id,kind));
        let (params,bound)=handler.as_ref().map(|h|(self.plan.action(h.action).params.len,h.args.len)).unwrap_or_default();
        let op=input_k::ce_input_scroll_call(SELECT & exact_core_plan::SCROLL_ACTIONS!=0,session.is_some(),
            handler.is_some(),previous,position.offset,params.into(),bound.into()).unwrap();
        if op==0{return Ok(())}
        if op<32{return Err(Verdict::ALL[op as usize])}
        let session=session.unwrap();
        let (w,h)=if op==33{
            let port=session.core().scroll_port(id).ok_or(Verdict::Dropped)?;
            (f64::from(port.width),f64::from(port.height))
        }else{(0.,0.)};
        let mut fields=[0;6];
        input_k::ce_input_scroll_action(horizontal,position.offset,position.maximum,w,h,&mut fields).unwrap();
        let top=f64::from_bits(fields[1]);
        let [x,y,c,d,e,f]=fields.map(|v|Value::Number(f64::from_bits(v)));
        let record=if op==33 {''','fn scroll_action(')
    text=span(text,'            Some(Value::record(alloc::vec![','                key,','''
            Some(Value::record(alloc::vec![x.clone(),y.clone(),c,d,e,f,''')
    text=span(text,'                let before = initial.get_or_insert_with','                if verdict != Verdict::Accepted','''
                let before=initial.get_or_insert_with(||{
                    let mut journal=input_k::holds::host::Session::new(1).unwrap();
                    journal.create(0).unwrap();
                    let session=self.session.as_ref().unwrap();
                    let action=session.handler(id,kind).expect("edge receiver");
                    for row in self.plan.action(action).writes.iter(){
                        let slot=self.plan.write(row).slot;
                        if let Some(value)=session.slot(slot){
                            let old=journal::write(&self.plan,slot,value);
                            assert_ne!(journal.acquire(0,slot.0,0,0,true,old.value.as_bytes()).unwrap(),0);
                        }
                    }
                    journal
                });
                let verdict=self.deliver_action(id,kind,None,writes);
                if repeated{
                    writes.truncate(first_write);
                    let session=self.session.as_ref().unwrap();
                    for i in 0..before.count(0).unwrap(){
                        let slot=exact_plan::SlotsId(before.identity(0,i).unwrap() as u32);
                        let after=journal::write(&self.plan,slot,session.slot(slot).expect("live root slot"));
                        if before.differs(0,i,after.value.as_bytes()).unwrap(){writes.push(after)}
                    }
                }''')
    text=span(text,'        match self.scroll(record.node','        Verdict::Accepted\n    }', '''
        let status=match self.scroll(record.node, ScrollMotion::Offset(offset), range, writes) {
            Ok(Some(_))=>32,Ok(None)=>0,Err(v)=>v as u32,
        };
        let op=input_k::ce_input_scroll_finish(status,SELECT & exact_core_plan::SCROLL_ACTIONS!=0,completed).unwrap();
        if op!=32 {return Verdict::ALL[op as usize]}
        let kind=exact_plan::EventKind::Scrollend;
        let target=self.session.as_ref().and_then(|session|{
            let id=session.shown_target(&self.view.numbers,record.node,record.node_generation)?;
            session.handler(id,kind).map(|_|id)
        });
        if let Some(id)=target{return self.deliver_action(id,kind,None,writes)}''')
    text=text.replace('for _ in 0..10_000 {','for attempt in 0.. {')
    text=span(text,'            let reached_kind = if frame.reached_start','                let repeated = initial.is_some();','''
            let edge=input_k::ce_input_edge(frame.reached_start,frame.reached).unwrap();
            if edge!=0 {
                let kind=exact_plan::EventKind::from_wire(edge as u8).unwrap();''')
    text=span(text,'            let next = match target','        }\n        self.log.refused.push', '''
            let mut next=[0;1];
            let mode=match target {WindowTarget::Prepare=>0,WindowTarget::Anchor=>1,WindowTarget::End=>2,WindowTarget::NativeClip=>3};
            let op=input_k::ce_input_settle(attempt,mode,edge!=0,frame.measured,offset,corrected,maximum,frame.offset,frame.maximum,cfg!(target_arch="aarch64"),&mut next).unwrap();
            offset=f64::from_bits(next[0]);
            target=match op {
                0=>return Ok(Some(ScrollPosition{offset,maximum})),16=>break,
                32=>WindowTarget::Prepare,33=>WindowTarget::Anchor,34=>WindowTarget::End,35=>WindowTarget::NativeClip,
                _=>unreachable!(),
            };''')
    text=span(text,'        let finite = |s: &str|','        let completed = record.phase', '''
        let mut row=[0;2];
        let op=input_k::ce_report_scroll(text.as_bytes(),&mut row).unwrap();
        if op==0 {return Verdict::Dropped}
        let offset=f64::from_bits(row[0]);
        let maximum=(op==2).then(||f64::from_bits(row[1]));''')
    text=span(text,'        let shown = {','        let Ok(text) = exact_engine_api::observation_text','''
        let editable={let scene=self.view.scene.snapshot();
        let item=scene.item(record.node);
        if !input_k::ce_input_observed_shown(is_scroll,record.revision,scene.header.revision,
            self.view.status.acknowledged_revision(),item.is_some(),record.node_generation,
            item.map_or(0,|i|i.node.generation),self.view.status.recovering()).unwrap(){return Verdict::Dropped}
        item.is_some_and(|i|i.node.flags & exact_scene::flag::EDITABLE!=0)};''')
    text=span(text,'        match (Observed::of(record.kind), Phase::of(record.phase))','\n    }\n}', '''
        #[cfg(exact_native)]
        let capture=self.receiver.captured||self.view.sites.field_policy;
        #[cfg(not(exact_native))]
        let capture=false;

        match input_k::ce_input_observed(record.kind,record.phase,capture,editable,self.plan.router.is_some()).unwrap(){
            #[cfg(exact_native)]
            32=>self.field_observation(record,Phase::of(record.phase).unwrap(),text,value,writes),
            33=>self.dispatch(&mut Event::Text{node:record.node,text:text.into()},writes),
            34=>self.back(writes),35=>self.report_scroll(record,text,writes),
            code=>Verdict::ALL[code as usize],
        }''')
    return seams.receiver(text)

def host(text):
    text=text.replace('        self.collect_host_commands(None);','        if !self.view.valid_input(){return}\n        self.collect_host_commands(None);')
    text=span(text,'            if !margin &&','        }\n    }','''
            let scroll=matches!(self.view.sites.site(core,slot),Some((Kind::Scroll,_)));
            let node=self.view.numbers.held(slot).or_else(||reader.number(slot));
            let edges=exact_core_plan::native_tables::scroll_edges(core,slot,margin);
            let [a,b,c,d]=edges;
            if input_k::ce_input_reveal_insets(margin,scroll,node.is_some(),a,b,c,d).unwrap(){
                self.window.resolved_host_commands.push(HostCommand::RevealInsets(node.unwrap(),edges));
            }''','fn reveal_insets(')
    text=span(text,'    let align =','    let (target, position)', '''
    let options=|block:&Value,inline:&Value,behavior:&Value,tag:u32,bits:u64| {
        let v=input_k::ce_input_reveal(block.as_str().unwrap_or("").as_bytes(),
            inline.as_str().unwrap_or("").as_bytes(),behavior.as_str().unwrap_or("").as_bytes(),tag,bits).unwrap();
        match v>>32 {
            0=>Some(RevealPosition::Align{block:v as u8,inline:(v>>8) as u8,smooth:v&65536!=0}),
            1=>Some(RevealPosition::Offset(v as u32)),_=>None,
        }
    };''')
    text=text.replace('options(block, inline, behavior),','options(block,inline,behavior,0,0)?,')
    text=span(text,'            let position = match offset','            let row = session','''
            let (tag,bits)=match offset{Value::Number(n)=>(1,n.to_bits()),Value::Option(None)=>(0,0),_=>(2,0)};
            let position=options(block,inline,behavior,tag,bits)?;''')
    text=span(text,'    let pictures = match files','    Some(Box::new(ShareRequest', '''
    let (kind,entries)=match files{
        Value::Option(None)=>(0,&[][..]),Value::List(items)=>(1,items.as_slice()),_=>(2,&[][..]),
    };
    if !input_k::ce_input_share(args.len() as u32,kind,entries.len() as u32).unwrap(){return None}
    let mut pictures=Vec::new();
    for entry in entries {
        let id=entry.as_str()?;
        if !input_k::ce_input_share_file(id.as_bytes()).unwrap(){return None}
        pictures.push(id[1..].to_owned());
    }''')
    text=span(text,'        let drained = session.drain_command_overloads','        let session_id', '''
        let op=|name:&str,n:usize|input_k::ce_collect_host_commands(name.as_bytes(),n as u32,
            cfg!(target_os="ios"),cfg!(exact_host_appkit),Self::HOST_REVEALS).unwrap();
        let drained=session.drain_command_overloads(|name,n|op(name,n as usize)!=0);''')
    text=text.replace('match (name.as_str(), args.as_slice())','match (op(&name,args.len()),args.as_slice())')
    for i,name in enumerate('setScheme focus blur focus_window hideWindow setWindowOpacity exitFullscreen insets scrollIntoView share scrollBy openURL'.split(),1):
        text=text.replace('("'+name+'", ',f'({i}, ')
    text=text.replace('(2, []) if cfg!(exact_host_appkit)','(4, [])').replace('(10, args) if cfg!(any(exact_host_appkit, target_os = "ios"))','(10, args)')
    text=span(text,'                    let scheme = match','                    if let Some(app)', '''
                    let scheme=input_k::ce_input_scheme(raw.as_bytes()).unwrap() as u8;
                    if scheme==255 {continue}''')
    text=span(text,'                    let opacity = if','                }\n                _ => continue,','''
                    PendingHostCommand::SetWindowOpacity(input_k::ce_input_opacity(value.to_bits()).unwrap())''')
    text=span(text,'                    let Some(id) = name.as_str()', '                }\n                (12, [url])','''
                    let Some(id)=name.as_str() else {continue};
                    let mut delta=[0;2];
                    if !input_k::ce_input_delta(id.as_bytes(),*x,*y,&mut delta).unwrap(){continue}
                    PendingHostCommand::ScrollBy(id.to_owned(),delta)''')
    text=span(text,'        let pictures = pending','        for cmd in pending',part('host'))
    text=text.replace('by_id.get(&id)','lookup(take(1)[0])')
    text=span(text,'                    let pictures = r','                    Some(Box::new(ShareRequest', '''
                    let pictures=take(r.pictures.len()).iter().map(|&i|lookup(i).map(|p|p.0))
                        .collect::<Option<Vec<_>>>()?;''')
    text=text.replace('PendingHostCommand::Focus(id) =>','PendingHostCommand::Focus(_) =>')
    text=text.replace('PendingHostCommand::ScrollBy(id, delta) =>','PendingHostCommand::ScrollBy(_, delta) =>')
    text=text.replace('RevealTarget::Element(id) => lookup','RevealTarget::Element(_) => lookup')
    return seams.commands(text)
