    let mut budget=budget;
    let old=w.try_resource::<R::Store>();
    let was=old.as_deref().map_or(&[][..],R::Store::entries);
    let limit=w.try_resource::<exact_game_physics_core::Limits>()
        .ok_or(StepError::Invalid("physics resources not set"))?.max_scratch_bytes;
    let mut state=[0;9];
    let check=|code,required|match code{
        0=>Ok(()),
        1=>Err(StepError::Overflow("scratch bytes")),
        _=>Err(StepError::Capacity{field:"max_scratch_bytes",required,limit:limit.into()}),
    };
    check(k::ps_begin(limit,inputs.len().try_into().unwrap(),was.len().try_into().unwrap(),&mut state).unwrap(),state[6])?;
    let owners:Vec<_>=was.iter().map(|p|entity(p.binding.collider)).collect();
    let rows:Vec<_>=inputs.iter().map(|input|{
        let b=input.binding();
        let previous=was.get(k::ps_lookup(&owners,entity(b.collider)).unwrap() as usize);
        (b,input.motion(),previous)
    }).collect();
    let keys:Vec<_>=rows.iter().map(|r|entity(r.0.collider)).collect();
    let mut order=vec![0;keys.len()];
    k::ps_order(&keys,&mut order).unwrap();
    let keys:Vec<_>=order.iter().map(|&i|keys[i as usize]).collect();
    let handles:Vec<_>=order.iter().map(|&i|inputs[i as usize].handle(i)).collect();
    let tags:Vec<_>=handles.iter().map(|&h|k::ps_tag(h).unwrap()).collect();
    let mut revisions=Vec::with_capacity(order.len());
    loop {
        let action=k::ps_revise(&keys,&tags,planar,&mut state).unwrap();
        if action==0 {break;}
        let cursor=state[1] as usize-usize::from(action==3||action==4);
        let idx=(handles[cursor]>>32) as usize;
        let (binding,motion,previous)=rows[idx];
        let owner=binding.collider;
        match action {
            5=>return Err(Refusal::local(2,owner,None,"duplicate source collider")),
            6=>return Err(SourceError::PlanarSection{owner}.into()),
            3=>{
                motion.check(owner)?;
                validate(w,binding,motion)?;
                if previous.filter(|p|p.binding.root==binding.root).is_some_and(|p|
                    !k::ps_continuous(&windows::motion(p.motion,false),&windows::motion(motion,false)).unwrap()){
                    return Err(Refusal::local(2,owner,None,"source start differs from its accepted end"));
                }
                continue;
            }
            4=>{}
            _=>unreachable!()
        }
        let visits=budget.used(Charge::Visits);
        let mut changes=Vec::new();
        let (mut receipt,known)=R::revise_input(&inputs[idx],owner,previous.map(|p|&p.receipt),&mut budget,&mut |change|{
            if k::ps_change(&mut state).unwrap()==0 {changes.push(change);}
        })?;
        check(k::ps_stage(changes.len().try_into().unwrap(),&mut state).unwrap(),state[6])?;
        if planar {receipt.planar()?;}
        if receipt.extent().is_some_and(|b|!k::ps_domain(&windows::bounds(b)).unwrap()){
            return Err(Refusal::local(3,owner,None,""));
        }
        let saved=binding.into();
        let flags=k::ps_revision(known,previous.is_some(),previous.is_some_and(|p|p.binding.root==binding.root),
            previous.is_some_and(|p|p.binding==saved),previous.is_some_and(|p|p.motion==motion),
            visits,budget.used(Charge::Visits)).unwrap();
        k::ps_finish(flags,&mut state).unwrap();
        let replaced=flags&1!=0;
        let slots=if replaced{Slots::default()}else{previous.unwrap().slots.clone()};
        if flags&4!=0 {receipt=previous.unwrap().receipt.clone();}
        let changes=changes.iter().map(|c|{
            let wake=c.moved()==rigid::Moved::Shape;
            let parts=[&c.old,&c.new];
            let patches=parts.map(|p|p.as_ref().map_or([None;6],Slots::patches));
            let obs:[_;12]=std::array::from_fn(|i|patches[i/6][i%6].map_or_else(k::PsPatchObservation::default,|q|{
                let [x,y]=q.words();
                k::PsPatchObservation{x,y,slot:slots.get(q).map_or(1<<32,u64::from),present:1}
            }));
            let mut stale=[0;12];
            k::ps_change_slots(wake,&obs,&mut stale).unwrap();
            let bounds=std::array::from_fn(|i|parts[i].as_ref().map(|p|{
                (p.bounds(),std::array::from_fn(|j|stale[6*i+j].try_into().ok()))
            }));
            Changed{wake,bounds}
        }).collect();
        revisions.push(Revision{
            material_changed:flags&2!=0,names:Names::default(),
            kept:Kept{receipt,binding:saved,motion,slots},
            previous:previous.map(|p|(p.receipt.extent(),p.motion,p.binding)),
            changes,replaced,input:idx,
        });
    }
    let mut omitted=vec![0;owners.len()];
    let count=k::ps_omitted(&keys,&owners,&mut omitted).unwrap() as usize;
    let removed=omitted[..count].iter().map(|&i|was[i as usize].clone()).collect();
    Ok(Self{revisions,removed,budget,dirty:state[7]!=0})
