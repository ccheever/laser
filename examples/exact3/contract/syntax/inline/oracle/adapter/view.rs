let x=d.list(nodes);
let sites=ctx.compiled_sites.map(|s|s.iter().cloned().collect::<Vec<_>>());
let compiled=ctx.compiled.map(|s|s.iter().cloned().collect::<Vec<_>>());
#[cfg(test)]
let force=vnext::FORCE_ALL_ARM_GATES.with(|f|f.get());
#[cfg(not(test))]
let force=false;
let values=[ctx.instance.into(),ctx.next_tag.into(),ctx.capture_callers.into(),d.put(&compiled),d.put(&sites),force.into()];
let config=d.row(0,0,&values);
let visit=ctx.route_entry.as_ref().map_or(0,|v|{
    let p=[d.text(&v.route),d.text(&v.entry),v.parent_instance.into(),v.depth as u64];
    d.row(0,0,&p)
});
let frame=[ctx.site_depth as u64,ctx.tabs.into(),d.list(&ctx.arms),d.list(&ctx.gates),d.list(&ctx.binders),visit];
let saved=d.row(0,0,&frame);
let state=d.run(35,x,config,saved);
let errors=d.list(&ctx.errors);
d.reply(state,5,errors);
let mut regions=0;
let mut instances=0;
let load=|d:&crate::inline_loan::Doc,scope:u64,ctx:&mut Ctx<'_>|{
    ctx.site_depth=d.at(scope,0) as usize;
    ctx.tabs=d.get(d.at(scope,1));
    ctx.arms=d.get(d.at(scope,2));
    ctx.gates=d.get(d.at(scope,3));
    ctx.binders=d.get(d.at(scope,4));
    let v=d.at(scope,5);
    ctx.route_entry=(v!=0).then(||RouteVisit{
        route:d.get(d.at(v,0)),entry:d.get(d.at(v,1)),parent_instance:d.get(d.at(v,2)),depth:d.get(d.at(v,3))
    });
};
loop{
    let request=d.run(36,state,0,0);
    if request!=0 && d.variant(request)==1{
        for task in d.get::<Vec<usize>>(d.at(request,0)){
            let task=task as u64;
            let parent=d.at(task,0);
            let slot=d.at(task,1) as usize;
            let old=d.at(parent,slot);
            let answer=if d.at(task,2)==1{
                d.put(&subst::subst_outcome_subject(&d.get(old),subst))
            }else{
                d.put(&subst_expr(&d.get(old),subst))
            };
            d.reply(parent,slot,answer);
        }
        continue;
    }
    ctx.next_tag=d.get(d.at(config,1));
    ctx.errors=d.get(d.at(state,5));
    for &pair in &d.fields(d.at(state,3))[regions..]{
        ctx.region_instances.insert(d.get(d.at(pair,0)),d.get(d.at(pair,1)));
        regions+=1;
    }
    for &item in &d.fields(d.at(state,4))[instances..]{
        ctx.instances.push(Instance{
            component:d.get(d.at(item,0)),parent:Some(d.get(d.at(d.at(item,1),0))),span:d.get(d.at(item,2))
        });
        instances+=1;
    }
    if request==0{
        #[cfg(test)]
        vnext::ARM_GATE_ARMS.with(|count|count.set(count.get()+d.at(state,6) as usize));
        return Ok(d.get(d.at(state,2)));
    }
    load(&d,d.at(request,2),ctx);
    let n=d.get::<Node>(d.at(request,0));
    let mut reply=Vec::new();
    let result=match &n{
        Node::Use{..}=>use_node::inline_use(&n,subst,ctx).map(|v|reply=v),
        Node::Children{span}=>inline_fill(None,*span,ctx,&mut reply),
        Node::Slot{name,span}=>inline_fill(name.as_deref(),*span,ctx,&mut reply),
        _=>unreachable!()
    };
    load(&d,saved,ctx);
    result?;
    let values=d.list(&reply);
    d.run(37,d.at(request,1),values,0);
    d.reply(config,1,ctx.next_tag.into());
    let errors=d.list(&ctx.errors);
    d.reply(state,5,errors);
}
