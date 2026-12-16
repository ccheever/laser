    let routes=plan.evaluation_router().ok().flatten();
    let Ok((bytes,ends))=crate::pages_bridge::pack(targets.iter().map(String::as_str)) else {
        return Proof::Refused(Reason::Unproved {why: crate::pages_bridge::WIDTH});
    };
    let mut order=vec![0;targets.len()];
    let count=k::web_pages_enumerate(&bytes,&ends,&mut order).unwrap();
    let mut cursor=[0;3];
    let mut current=None;
    loop {
        let [done,owner,id]=cursor;
        match k::web_pages_navigate(&owners,count.try_into().unwrap(),done,owner,id,&mut cursor).unwrap() {
            0=>return Proof::Static,
            1=>{
                let owner=cursor[1];
                let Some(handler)=plan.node(exact_plan::NodesId(owner)).handlers.iter()
                    .map(|h|plan.handler(h)).find(|h|h.event==EventKind::Navigate) else {
                    return Proof::Refused(Reason::MissingOwner{node:owner});
                };
                let action=plan.action(handler.action);
                let Ok(steps)=lower_eval(plan.code(action.body)) else {
                    return Proof::Refused(Reason::BootFailed);
                };
                current=Some(steps);
            },
            2=>{
                let target=&targets[order[cursor[2] as usize] as usize];
                let mut probe=NavigateProbe{
                    plan,routes:routes.as_deref(),slots:initial_slots.clone(),
                    param:Value::str(target),sent:false,commanded:false,
                };
                let failed=eval_run(current.as_ref().unwrap(),plan,&mut probe).is_err();
                let changed:Vec<_>=initial_slots.iter().enumerate()
                    .map(|(i,v)|u8::from(probe.slots.get(i)!=Some(v))).collect();
                let router=plan.router.map_or(u32::MAX,|id|id.0);
                let r=k::web_pages_probe(failed,probe.sent,probe.commanded,&changed,router).unwrap();
                if r==0 {continue;}
                let target=target.clone();
                return Proof::Refused(match r {
                    -1=>Reason::LinkFailed{target},
                    -2=>Reason::LinkEffect{target,effect:LinkEffect::Request},
                    -3=>Reason::LinkEffect{target,effect:LinkEffect::Command},
                    id=>Reason::LinkSlotWrite{target,slot:authored_name(plan.str(plan.slots[id as usize-1].name))},
                });
            }
            code=>panic!("invalid probe completion {code}"),
        }
    }
