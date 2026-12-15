    let slot=uf.and_then(|f|f.slot_arm);
    let mut props=u.args.iter();
    let mut actions=uf.into_iter().flat_map(|f|f.action_args.iter());
    let args=[0,has_props as u32,u.args.len,has_actions as u32,uf.map_or(0,|f|f.action_args.len),has_slot as u32,slot.is_some() as u32,scope.flat as u32];
    for op in crate::shapes_bridge::emit(28,&args,&[]).bytes(){
        match op {
            b'N'=>(),
            b'P'=>{
                let site=crate::shapes_bridge::emit(27,&[0,use_id.0,values.len() as u32,0],&[]);
                let expr=plan.arg(props.next().unwrap()).expr;
                values.push(census.expression(plan,expr,scope,&site));
            },
            b'A'=>callbacks.push(emit_action_prop_arg(plan,actions.next().unwrap(),use_id,callbacks.len(),scope,census)),
            b'S'=>fill=Some(emit_body(plan,slot.unwrap(),census,scope,split)?),
            b'E'=>captures=crate::shapes::environment(plan,scope),
            _=>unreachable!()
        }
    }
