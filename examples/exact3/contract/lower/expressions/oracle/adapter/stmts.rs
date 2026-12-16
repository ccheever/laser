use crate::{expr, LowerError, Lowerer};
use contract_syntax::{Expr, Node, Span, Stmt};
use contract_types::{Ref, Scope, Shapes, Ty};
use exact_plan::asm::Asm;
use exact_plan::{ActionsId, Opcode};
use std::collections::BTreeSet;
const EFFECTS:&str="@local/effects";

fn emit(asm:&mut Asm,kind:u32,a:u32,b:u32,count:u16){
    let mut bytes=[0;20];
    let n=cl_ffi::cl_expr_statement_bytes(kind,a,b,count.into(),asm.position(),&mut bytes).unwrap();
    assert!(n>0 && n!=u32::MAX);
    asm.expressions_append(&bytes[..n as usize]);
}

fn checked_target(kind:u32,index:Option<usize>,count:usize)->usize {
    let value=cl_ffi::cl_expr_checked_target(kind,index.map_or(u64::MAX,|i|i as u64),count as u64).unwrap();
    match value>>32 {
        0=>value as usize,
        1=>panic!("the type pass resolved it"),
        2=>panic!("the action declared its effect receiver"),
        3=>panic!("called `Option::unwrap()` on a `None` value"),
        4=>panic!("no entry found for key"),
        _=>panic!("invalid target projection"),
    }
}

impl Lowerer<'_> {
    pub(crate) fn action_body(&mut self,action:ActionsId,body:&[Stmt],scope:&Scope)->Result<(),LowerError>{
        let first=self.sites.as_ref().map_or(0,|s|s.writes.len());
        let mut asm=Asm::new();
        let mut code=None;
        let mut step=0;
        loop {
            step=cl_ffi::cl_expr_action_step(step,self.origin.is_some(),self.sites.is_some()).unwrap();
            match step {
                1=>self.origin.as_mut().unwrap().set_action(action),
                2=>self.block(action,&mut asm,body,scope,&mut 0)?,
                3=>code=Some(crate::expr::finish(&mut self.b,std::mem::take(&mut asm))),
                4=>for (pc,_) in &mut self.sites.as_mut().unwrap().writes[first..] {
                    *pc=cl_ffi::cl_expressions_write_pc(action.0,u32::try_from(*pc).expect("unrelocated PC")).unwrap();
                }
                5=>{self.b.set_action_body(action,code.unwrap());return Ok(())}
                _=>panic!("invalid action request")
            }
        }
    }

    pub(crate) fn slot_named(&self,name:&str)->exact_plan::SlotsId{
        let index=self.slot_names.get(name).copied();
        let slots=self.slots.iter().map(|s|s.0).collect::<Vec<_>>();
        let mutations=self.mutation_slots.iter().map(|s|s.0).collect::<Vec<_>>();
        let mutation=matches!(index,Some(Err(_)));
        let i=checked_target(1,index.map(|entry|entry.unwrap_or_else(|i|i)),
            if mutation {mutations.len()} else {slots.len()});
        exact_plan::SlotsId(cl_ffi::cl_expressions_slot_named(&slots,&mutations,mutation,u32::try_from(i).expect("projection exceeds u32")).unwrap())
    }

    fn block(&mut self,action:ActionsId,asm:&mut Asm,stmts:&[Stmt],scope:&Scope,locals:&mut u16)->Result<(),LowerError>{
        let mut scope=scope.clone();
        let mut cursor=[0;2];
        loop {
            let i=cursor[0] as usize;
            let (tag,named,read)=match stmts.get(i) {
                Some(Stmt::Let{..})=>(32,false,false),
                Some(Stmt::Command{span,..})=>{
                    let shapes=&self.types.shapes;
                    let named=shapes.named_origin_add(*span);
                    (34,named,named && uses_write_id(&stmts[i+1..],*span,shapes))
                }
                _=>(0,false,false)
            };
            let step=cl_ffi::cl_expr_block_next(&mut cursor,u32::try_from(stmts.len()).expect("projection exceeds u32"),tag,named,read).unwrap();
            match step>>32 {
                1=>{
                    let Stmt::Let{name,expr,..}=&stmts[i] else {unreachable!()};
                    let ty=expr::compile(self,asm,expr,&scope,locals)?;
                    asm.bind_local();
                    let at=crate::next_local(locals,expr.span())?;
                    scope.push(vec![(name.clone(),Ref::Local(at.into()),ty)]);
                }
                2=>{
                    let Stmt::Command{args,span,..}=&stmts[i] else {unreachable!()};
                    self.origin_write(asm,args,*span,&scope,*locals,true)?;
                    scope.push_write_id(*span,crate::next_local(locals,*span)?.into());
                }
                3=>self.stmt(action,asm,&stmts[i],&scope,locals)?,
                4=>{*locals-=1;asm.drop_local();}
                5=>return Ok(()),
                _=>panic!("invalid block request")
            }
        }
    }

    fn record_host_call(&mut self,action:ActionsId,asm:&Asm,span:Span){
        if let Some(map)=self.sites.as_mut().and_then(|s|s.commands.as_mut()){
            map.insert((action,asm.position() as usize),span);
        }
    }

    pub(crate) fn local_write(&mut self,body:&[Stmt],writes:&mut Vec<exact_plan::SlotsId>){
        let plan=self.b.plan();
        let (mut names,mut modules,mut commands)=(vec![],vec![],vec![]);
        for m in &plan.modules {
            let key=plan.source(m.source).name;
            let package=plan.str(m.package);
            modules.extend([key.0,u32::try_from(names.len()).expect("projection exceeds u32"),u32::try_from(package.len()).expect("projection exceeds u32")]);
            names.extend_from_slice(package.as_bytes());
            if contract_syntax::inline::commands(body,plan.str(key)){commands.push(key.0);}
        }
        let mut slot=plan.mutations.iter().find(|m|plan.str(m.name)==EFFECTS).map(|m|m.slot);
        let mode=cl_ffi::cl_expressions_local_write(&names,&modules,&commands,slot.map_or(u32::MAX,|s|s.0)).unwrap();
        let (mut unit,mut ty,mut init,mut mutation)=(None,None,None,None);
        let mut step=0;
        loop {
            step=cl_ffi::cl_expr_receiver(mode,step).unwrap();
            match step {
                0=>break,
                1=>unit=Some(self.b.primitive(exact_plan::TypeKind::Unit)),
                2=>ty=Some(self.b.option(unit.unwrap())),
                3=>init=Some(self.b.constant(&exact_plan::Value::Option(None))),
                4=>slot=Some(self.b.slot(EFFECTS,ty.unwrap(),init.unwrap())),
                5=>mutation=Some(self.b.mutation(EFFECTS,slot.unwrap(),unit.unwrap())),
                6=>{self.b.set_mutation_mode(mutation.unwrap(),exact_plan::MutationMode::Parallel);}
                7=>writes.push(slot.unwrap()),
                _=>panic!("invalid receiver request")
            }
        }
    }
    fn emit_command(&mut self,asm:&mut Asm,action:ActionsId,name:&str,argc:usize,span:Span)->Result<(),LowerError>{
        let count=arguments(argc,span)?;
        self.record_host_call(action,asm,span);
        let p=self.b.plan();
        let pkg=p.module_named(name).map_or("",|m|p.str(m.package));
        match cl_ffi::cl_expr_command_target(name.as_bytes(),pkg.as_bytes()).unwrap(){
            1=>{
                let id=checked_target(2,p.mutations.iter().position(|m|p.str(m.name)==EFFECTS),p.mutations.len());
                emit(asm,35,u32::try_from(id).expect("projection exceeds u32"),self.b.str(name).0,count);
            }
            kind @ (2|3)=>{self.sets_locale|=kind==3;emit(asm,34,self.b.str(name).0,0,count);}
            _=>panic!("invalid command target")
        }
        Ok(())
    }
    fn stmt(&mut self,action:ActionsId,asm:&mut Asm,stmt:&Stmt,scope:&Scope,locals:&mut u16)->Result<(),LowerError>{
        match stmt {
            Stmt::Let{..}=>unreachable!(),
            Stmt::Assign{target,expr,span}=>{
                let want=self.slot_names.get(target.as_str()).and_then(|i|i.as_ref().ok())
                    .and_then(|&i|self.types.components[self.components.active_component].slots.get(i)).cloned();
                let mut have=None;
                let mut step=0;
                loop {
                    step=cl_ffi::cl_expr_assign_step(step,want.is_some(),self.sites.is_some()).unwrap();
                    match step {
                        1=>have=Some(expr::compile(self,asm,expr,scope,locals)?),
                        2=>crate::tagged_enums::coerce_id(asm,have.as_ref().unwrap(),want.as_ref().unwrap()),
                        3=>self.sites.as_mut().unwrap().writes.push((asm.position().into(),*span)),
                        4=>emit(asm,33,self.slot_named(target).0,0,0),
                        0=>break,
                        _=>panic!("invalid assignment request"),
                    }
                }
            }
            Stmt::Send{source,args,target,span,..}=>{
                let activity=cl_ffi::cl_expr_activity(source.as_bytes()).unwrap();
                let params=self.source_params.get(source.as_str()).cloned();
                let mut ids=vec![];
                let mut events=vec![0;3*args.len()+3];
                let size=cl_ffi::cl_expr_send_plan(u32::try_from(args.len()).expect("projection exceeds u32"),params.as_ref().map_or(0,|p|u32::try_from(p.len()).expect("projection exceeds u32")),activity,&mut events).unwrap();
                let mut have=Ty::Unknown;
                let mut name=None;
                for &request in &events[..size as usize] {
                    let i=request as u32 as usize;
                    match request>>32 {
                        1=>have=expr::compile(self,asm,&args[i],scope,locals)?,
                        2=>crate::tagged_enums::coerce_id(asm,&have,&params.as_ref().unwrap()[i]),
                        3=>ids.push(self.ty_id(&contract_types::activity_option_type(source,i).unwrap_or_else(||have.clone()))?.0),
                        4=>{
                            let mut descriptor=vec![0;ids.len()*11];
                            let size=cl_ffi::cl_expr_activity_descriptor(&ids,&mut descriptor).unwrap();
                            asm.str(self.b.str(std::str::from_utf8(&descriptor[..size as usize]).unwrap()));
                        }
                        5=>{name=Some(self.b.str(source));self.record_host_call(action,asm,*span);}
                        6=>emit(asm,35,self.mutations[checked_target(4,self.mutation_names.get(target.as_str()).copied(),self.mutations.len())].0,name.unwrap().0,arguments(i,*span)?),
                        _=>panic!("invalid send request")
                    }
                }
            }
            Stmt::Refresh{target,..}|Stmt::More{target,..}|Stmt::Retry{target,..}=>{
                let i=checked_target(3,self.root.resources.iter().position(|r|r.name==*target),self.resources.len());
                let tag=match stmt {Stmt::Refresh{..}=>36,Stmt::More{..}=>37,_=>38};
                emit(asm,tag,self.resources[i].0,u32::from(self.root.resources[i].pages.is_some()),0);
            }
            Stmt::Call{body,..}=>self.block(action,asm,body,scope,locals)?,
            Stmt::Command{name,args,span}=>{
                let origin=self.origin.as_ref().is_some_and(|o|o.has_write(*span));
                let canvas=matches!(args.get(1),Some(Expr::Str(s,_)) if self.canvas_targets.contains(s));
                let idx=cl_ffi::cl_expr_observe_record(name.as_bytes()).unwrap();
                let fields=match args.get(idx as usize){Some(Expr::Call(_,fields,_))=>fields.as_slice(),_=>&[]};
                let keys:Vec<_>=fields.iter().enumerate().map(|(i,f)|if matches!(f,Expr::NamedArg(..)){u32::try_from(i).expect("projection exceeds u32")}else{u32::MAX}).collect();
                let mut events=vec![0;10+keys.len()*2];
                let n=cl_ffi::cl_expr_command_plan(name.as_bytes(),u32::try_from(args.len()).expect("projection exceeds u32"),origin,canvas,&keys,&mut events).unwrap();
                if n==u32::MAX {panic!("index out of bounds: the len is 0 but the index is 0")}
                assert!(n>0);
                let mut ordered=vec![];
                let mut emitted=0;
                for event in &events[..n as usize] {
                    let id=*event as u32 as usize;
                    match event>>32 {
                        1=>self.origin_write(asm,args,*span,scope,*locals,false)?,
                        2=>if let Err(e)=crate::theme::set_mode_args(&self.cx,args,*span){self.push(e);},
                        3=>share_pictures(&self.root.view,args)?,
                        4=>crate::frames::check_command(&self.root.view,name,args)?,
                        5=>crate::native::check_command(self.b.plan(),&self.root.view,name,args,*span)?,
                        6=>ordered=expr::command_args(name,args),
                        7=>crate::collection::check_reveal(self.reveal_view,&ordered)?,
                        8=>{
                            for arg in &ordered {expr::compile_or_none(self,asm,*arg,scope,locals)?;}
                            emitted=ordered.len();
                        }
                        9=>{expr::compile_or_none(self,asm,Some(&Expr::Str("iframe".into(),*span)),scope,locals)?;emitted+=1;}
                        10=>self.emit_command(asm,action,name,if id==u32::MAX as usize{emitted}else{id},*span)?,
                        11=>{expr::compile_or_none(self,asm,Some(&args[id]),scope,locals)?;}
                        12=>{expr::compile_or_none(self,asm,Some(&Expr::Str("info".into(),args[0].span())),scope,locals)?;}
                        op @ (13|14)=>{
                            let Expr::NamedArg(key,value,at)=&fields[id] else {unreachable!()};
                            let key=Expr::Str(key.clone(),*at);
                            expr::compile_or_none(self,asm,Some(if op==13{&key}else{value.as_ref()}),scope,locals)?;
                        }
                        15=>return crate::err("lower-game-message","name a surface, topic and payload",*span),
                        16=>{expr::compile(self,asm,&args[id],scope,locals)?;}
                        17=>{let t=expr::compile(self,asm,&args[id],scope,locals)?;asm.number(self.ty_id(&t)?.0.into());}
                        18=>if expr::compile(self,asm,&args[id],scope,locals)?!=Ty::String{
                            return crate::err("lower-game-message","sendGameMessage request ID must be a string",*span)
                        }
                        19=>emit(asm,34,self.b.str(name).0,0,u16::try_from(id).expect("command arity")),
                        _=>panic!("invalid command request")
                    }
                }
            }
            Stmt::If{cond,then,otherwise,..}|Stmt::Match{subject:cond,some:(_,then),none:otherwise,..}=>{
                let some=if let Stmt::Match{some,..}=stmt{Some(&some.0)}else{None};
                let mut ty=Ty::Unknown;
                let mut inner=scope.clone();
                let (mut alt,mut end)=(None,None);
                for i in 0.. {
                    match cl_ffi::cl_expr_branch(some.is_some(),i).unwrap(){
                        0=>{assert!(end.is_some());break}
                        1=>ty=expr::compile(self,asm,cond,scope,locals)?,
                        op @ (2|3)=>{
                            alt=Some(asm.label());end=Some(asm.label());
                            if op==2{asm.jump_if_false(alt.unwrap());}else{asm.jump_if_none(alt.unwrap());}
                        }
                        4=>self.block(action,asm,then,&inner,locals)?,
                        5=>{
                            asm.simple(Opcode::Unwrap).bind_local();
                            let at=crate::next_local(locals,cond.span())?;
                            let bound=match &ty {Ty::Option(t)=>*t.clone(),_=>Ty::Unknown};
                            inner.push(vec![(some.unwrap().clone(),Ref::Local(at.into()),bound)]);
                        }
                        6=>{asm.jump(end.unwrap()).place(alt.unwrap());}
                        7=>{*locals-=1;asm.drop_local();}
                        8=>self.block(action,asm,otherwise,scope,locals)?,
                        9=>{asm.place(end.unwrap());}
                        10=>{asm.simple(Opcode::Pop);}
                        _=>unreachable!()
                    }
                }
            }
            Stmt::MatchArms{subject,outcome,arms,span}=>{
                use crate::match_view as mv;
                let mut frame=[0;3];
                let mut kind=None;

                let mut slot=None;
                let mut end=None;
                let mut next=None;
                let mut inner=scope.clone();
                let mut bindings=vec![];
                let mut entries=vec![];
                loop {
                    let arm=frame[1] as usize;
                    let step=cl_ffi::cl_expr_match_step(&mut frame,u32::try_from(arms.len()).expect("projection exceeds u32"),u32::try_from(bindings.len()).expect("projection exceeds u32"),
                        outcome.is_some(),false,true).unwrap();
                    match step>>32 {
                        1=>kind=Some(mv::classify_subject(self,subject,outcome.as_deref(),scope,*span)?),
                        2=>{},
                        3=>{expr::compile(self,asm,subject,scope,locals)?;}
                        4=>{asm.bind_local();slot=Some(crate::next_local(locals,subject.span())?);}
                        5=>end=Some(asm.label()),
                        6=>next=Some(asm.label()),
                        7=>{
                            mv::emit_pattern_cond(self,asm,kind.as_ref().unwrap(),&arms[arm].pattern,scope,locals,
                                &mut |_,asm,_,_| {if let Some(i)=slot {asm.load_local(i);} Ok(())})?;
                            asm.jump_if_false(next.unwrap());
                        }
                        8=>{
                            bindings=mv::resolve_arm_bindings(self,kind.as_ref().unwrap(),&arms[arm].pattern,arms[arm].span)?;
                            inner=scope.clone();
                        }
                        9=>{
                            let (name,ty,src)=&bindings[step as u32 as usize];
                            mv::emit_arm_binding_value(self,asm,src,ty,scope,locals,
                                &mut |_,asm,_,_| {if let Some(i)=slot {asm.load_local(i);} Ok(())})?;
                            asm.bind_local();
                            let i=crate::next_local(locals,arms[arm].span)?;
                            entries.push((name.clone(),Ref::Local(i.into()),ty.clone()));
                        }
                        10=>inner.push(std::mem::take(&mut entries)),
                        11=>self.block(action,asm,&arms[arm].body,&inner,locals)?,
                        13=>{},
                        15|18=>{*locals-=1;asm.drop_local();}
                        16=>{asm.jump(end.unwrap()).place(next.unwrap());}
                        17=>{asm.place(end.unwrap());}
                        20=>break,
                        _=>panic!("invalid match request")
                    }
                }
            }
        }
        Ok(())
    }
}

pub(crate) fn canvas_targets(nodes:&[Node])->BTreeSet<String>{
    let mut attrs=vec![];
    let mut names=vec![];
    for node in Node::walk(nodes){
        if let Node::Element{tag,attrs:attributes,..}=node {
            for a in attributes {
                let (kind,key)=match &a.value {
                    Expr::Ident(s,_) =>(7,s.as_str()),
                    Expr::Call(s,..)=>(10,s.as_str()),
                    _=>(0,"")
                };
                attrs.extend([u32::from(tag=="canvas"),u32::from(a.name=="surface"),kind,u32::try_from(names.len()).expect("projection exceeds u32")]);
                names.push(key);
            }
        }
    }
    let mut ids=vec![0;names.len()];
    let n=cl_ffi::cl_expressions_canvas_targets(&attrs,1,1,&mut ids).unwrap();
    ids[..n as usize].iter().map(|&i|names[i as usize].to_owned()).collect()
}

fn uses_write_id(stmts:&[Stmt],site:Span,shapes:&Shapes)->bool{
    let words=|s:Span|[s.line,s.col,s.end_col,s.source_id];
    let mut nodes:Vec<_>=stmts.iter().collect();
    let (mut rows,mut reads)=(vec![],vec![]);
    let mut i=0;
    while i<nodes.len(){
        let (first,start)=(nodes.len(),reads.len());
        let mut project=|e:&Expr|for node in e.walk(){
            if let Some(s)=shapes.write_id_site(node){reads.extend(words(s));}
        };
        match nodes[i] {
            Stmt::Let{expr,..}|Stmt::Assign{expr,..}=>project(expr),
            Stmt::Command{args,..}|Stmt::Send{args,..}=>args.iter().for_each(&mut project),
            Stmt::Call{args,body,..}=>{args.iter().for_each(&mut project);nodes.extend(body);}
            Stmt::If{cond,then,otherwise,..}=>{project(cond);nodes.extend(then);nodes.extend(otherwise);}
            Stmt::Match{subject,some,none,..}=>{project(subject);nodes.extend(&some.1);nodes.extend(none);}
            Stmt::MatchArms{subject,outcome,arms,..}=>{
                project(subject);
                if let Some(gate)=outcome.as_ref().and_then(|o|o.gate.as_deref()){project(gate);}
                for arm in arms {nodes.extend(&arm.body);}
            }
            _=>{}
        }
        rows.extend([u32::try_from(reads.len()-start).unwrap(),u32::try_from(nodes.len()-first).unwrap()]);
        i+=1;
    }
    match cl_ffi::cl_expr_write_scan(&words(site),&rows,&reads,stmts.len().try_into().unwrap()).unwrap() {
        0=>false,1=>true,_=>panic!("invalid statement projection"),
    }
}

fn arguments(count:usize,span:Span)->Result<u16,LowerError>{
    u16::try_from(cl_ffi::cl_expressions_arguments(count as u64).unwrap()).map_err(|_|LowerError{
        id:crate::OPERAND_LIMIT,
        message: crate::expr::limit_message(2,count,""),
        span,
    })
}
