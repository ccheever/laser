// Lend immutable code ranges from the owners of the selected view, reader
// and route facts. K selects the roots and follows all reachable edges.
fn mutation_walk(plan:&Plan, root:Option<exact_plan::Code>, query:u32, router:u32)->bool {
    let mut rows=Vec::new();
    let mut add=|kind:u32,id:u32,code:exact_plan::Code|{
        rows.push(k::WebMutationCode{kind,id,offset:code.offset,length:code.len});
    };
    if let Some(code)=root { add(0,0,code); }
    let routed=plan.facts.route_arms.is_some();
    if query==0 && root.is_none() && !routed {
        for b in plan.view_bindings(){add(1,0,b.expr);}
        for r in &plan.regions {add(1,0,r.subject);add(1,0,r.key);}
        for h in plan.view_handlers(){
            for c in crate::active::handler_codes(plan,&h){ add(1,0,c); }
        }
        for m in &plan.mutations {
            if let Some(a)=m.then {add(1,0,plan.action(a).body);}
        }
        for t in plan.timers.iter() {
            add(1,0,t.gate);
            add(1,0,t.key);
            add(1,0,plan.action(t.action).body);
        }
    }
    if query==2 || (query==0 && root.is_none() && routed) {
        for c in crate::regions::codes(plan){add(2,0,c);}
    }
    if query==2 {
        for (i,s) in plan.slots.iter().enumerate(){add(3,i.try_into().unwrap(),s.init);}
    }
    for (i,d) in plan.derives.iter().enumerate(){
        add(4+d.owner.is_some() as u32,i.try_into().unwrap(),d.body);
    }
    for (i,r) in plan.resources.iter().enumerate(){
        for c in crate::active::resource_inputs(plan,r){add(6,i.try_into().unwrap(),c);}
    }
    let value=k::web_mutation_walk(&plan.code,&rows,query,routed as u8,router).unwrap();
    k::checked(value).expect("validated code descriptors")==1
}
