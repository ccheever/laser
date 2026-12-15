    let rows=ops.iter().flat_map(|i| {
        let id=i.args[0] as u32;
        let fact=match i.op {
            Opcode::LoadDerive if plan.derives.get(id as usize).is_some()=>
                crate::derive::read_may_refuse(plan,id) as u32,
            Opcode::StoreSlot=>2*plan.slots.get(id as usize)
                .is_some_and(|s|crate::active::numeric(plan,s.ty)) as u32,
            _=>0
        };
        [i.op as u32,id,fact]
    }).collect::<Vec<_>>();
    let flags=scope.page as u32 + 2*transactional as u32 + 4*scope.alternatives as u32
        + 8*scope.ordered as u32 + 16*action as u32 + 32*(action && guarded(plan,None)) as u32;
    let schedule=u32::try_from(crate::expr_k::web_expr_schedule(flags,&rows).unwrap()).unwrap();
    let ordered=schedule&1!=0;
    let join_lists=schedule&2!=0;
    let defer_writes=schedule&4!=0;
    if schedule&24!=0 {
        statements.push_str(&crate::expr_k::write(|dst|
            crate::expr_k::web_expr_budget(schedule&8!=0,schedule&16!=0,dst).unwrap()).unwrap());
    }
