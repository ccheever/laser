    let projection=path(plan,text);
    let depth=projection.as_ref().filter(|(op,_)|op.op==Opcode::LoadItem).map_or(0,|(op,_)|op.args[0] as u32);
    let direct=projection.as_ref().is_some_and(|(op,f)|op.op==Opcode::LoadItem&&!f.is_empty());
    let chain:Vec<_>=frames(plan,arm).collect();
    let node=plan.node(NodesId(site as u32));
    let mut facts=vec![direct as u32,depth,crate::list_window::contains_node(plan,&node) as u32,authored.live as u32,chain.len() as u32];
    let stacks=crate::regions::stack_views(plan);
    for &id in &chain {
        facts.extend([id.0,(plan.region(id).kind==RegionKind::Each) as u32,stacks.contains(&(id.0 as usize)) as u32,
            crate::route_scroll::entry_tabs(plan,id).is_some() as u32]);
    }
    // FRAME
    let loop_row=plan.region(region);
    let subject=list_path(plan,loop_row.subject,authored.live);
    let mut name="";
    let mut gate=false;
    let mut index=0;
    let mut base=0;
    let mut len=0;
    let mut source=Ok(false);
    if let Some((op,fields))=&subject {
        index=op.args[0] as usize;
        len=fields.len() as u32;
        source=authored.check(site,region,op.op==Opcode::LoadResource);
        base=match op.op {
            Opcode::LoadSlot=>1,
            Opcode::LoadDerive=>{name=plan.str(plan.derives[index].name);2},
            Opcode::LoadBound=>3,
            Opcode::LoadResource=>{gate=!plan.resources[index].gate.is_empty();4},
            _=>0
        };
    }
    let key=path(plan,loop_row.key);
    let valid=key.as_ref().is_some_and(|(i,k)|i.op==Opcode::LoadItem && i.args[0]==0 && !k.is_empty());
    let filtered=ops(plan,loop_row.subject).any(|op|op.op==Opcode::Filter);
    let mut args=vec![subject.is_some() as u32,filtered as u32,authored.live as u32,
        source.as_ref().map_or(2,|&b|b as u32),node.handlers.len,valid as u32,base,gate as u32,len];
    for id in node.bindings.iter() {
        let b=plan.binding(id);
        args.push(if source_binding(true,&b)||crate::expr::constant(plan,b.expr,&Scope::default()).is_some() {0}
            else if b.kind==exact_plan::BindingKind::Prop && b.id==exact_kernel_style::PropId::TestId as u16 {1}
            else {2});
    }
    let reason=source.err().unwrap_or_default();
    // RESULT
