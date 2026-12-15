include!("forward.rs");

fn forward_cases() {
    use exact_core::layout_seam::Constraints;
    use exact_plan::{ComponentUsesId, EventKind};
    let src = include_str!("forward.contract");
    let bound = src.replace("choose(id: string)", "choose(prefix: string, id: string)")
        .replace("onPick=choose)", "onPick=choose(\"bound\"))")
        .replace("picked = id", "picked = `${prefix}:${id}`");
    for (name, source, answer) in [("forward_plain",src,"beta"),("forward_bound",&bound,"bound:beta")] {
        let p = contract::compile_at_tier(source, contract::ComponentTier::Frames).unwrap();
        let (bytes, defs, uses) = frame_bytes(&p);
        assert!(bytes.len() <= 255);
        let mut hits = 0;
        for id in 0..p.actions.len() {
            let action = ActionsId(id as u32);
            let Some((def, k)) = p.component_action_prop(action) else {
                record_bytes(name,95,&bytes,&[],&[defs,uses,id as u64,16,0,0],0,&[0]);
                continue;
            };
            for (depth, key, status, result) in [(16,0,3,&[][..]),(15,0,0,&[1]),(0,u64::MAX,9,&[])] {
                record_bytes(name,95,&bytes,&[],&[defs,uses,id as u64,depth,key,0],status,result);
            }
            for index in 0..p.component_uses.len()+1 {
                let use_id = ComponentUsesId(index as u32);
                let mut input = [defs,uses,id as u64,0,index as u64+1,def.0.into()];
                let target = p.use_frame(use_id).and_then(|frame|frame.action_args.iter().nth(k as usize))
                    .map(|row|p.component_use_action(row));
                if let Some(row) = target {
                    hits += 1;
                    let result = [3,1,row.target.0.into(),row.curried.start.into(),row.curried.len.into()];
                    record_bytes(name,95,&bytes,&[],&input,0,&result);
                } else {
                    record_bytes(name,95,&bytes,&[],&input,9,&[]);
                }
                input[5] += 1;
                input[3] = 15;
                record_bytes(name,95,&bytes,&[],&input,0,&[2,16]);
            }
        }
        assert!(hits >= 2);
        let mut session = exact_core_link::boot(p,10,Constraints::new(400*64,600*64),StyleColumn::Web).unwrap();
        let target = session.target("pick-beta").unwrap();
        session.dispatch(target,EventKind::Press,None).unwrap();
        assert_eq!(session.slot(SlotsId(0)).unwrap().as_str(),Some(answer));
    }
}
