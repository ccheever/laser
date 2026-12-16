    // Only canonical leaves and declared drop/rename operations have
    // closed descriptors here. Shapes cannot identify an opaque Apply.
    let scalar=|s:&Shape|match s {
        Shape::Bool=>Some(1),Shape::U32=>Some(2),Shape::U64=>Some(3),
        Shape::F32=>Some(4),Shape::F64=>Some(5),_=>None,
    };
    let mut prepared=None;
    let mut chosen=Vec::new();
    let mut bank=Vec::new();
    if let (Some(old),Some(target))=(scalar(args.old),scalar(&args.now)) {
        if fault==0 && !steps.iter().any(Migration::is_typed) && args.steps.is_empty() {
            let def=schema.registration.load_hook.as_ref().map(|m|m.definition());
            let m=def.map(|m|m.registry).unwrap_or_default();
            let ids=def.map(path_ids).unwrap_or_default();
            let words=descriptors(steps);
            chosen.resize(steps.len(),0);
            bank.resize(steps.len(),Default::default());
            let queued=crate::ks::gc_saves_arguments(p.input,p.version,cfg!(exact_game_two_contacts),&mut []).unwrap();
            if queued!=u32::MAX {
                let state=crate::ks::gc_saves_begin(&m,ids,&bytes[..28],if REPORT {1}else{2},
                    request.path,old,target,queued,p.resources.iter().any(|e|e.digest.is_some()),
                    0,0,&words,&mut vec![0;words.len()],&mut chosen,&mut bank).unwrap();
                if state.step.stage!=1 {return Err(DecodeError::Reshaped{ty:args.id}.into())}
                prepared=Some(state);
            }
        }
    }
    let mut argument = |bytes: &[u8]| -> Result<Vec<u8>, LoadError> {
        if let Some(state)=prepared.as_mut() {
            let mut raw=[0;8];
            let row=crate::ks::gc_saves_argument(state,hook,&bank,&chosen,bytes,&mut raw).unwrap();
            let at=row.at as usize;
            match row.code {
                0=>{},
                1=>return Err(DecodeError::End{at}.into()),
                2=>return Err(DecodeError::Invalid{at,what:if at==0 {"a bool"}else{"the end of the value"}}.into()),
                _=>return Err(DecodeError::Reshaped{ty:args.id}.into()),
            }
            if REPORT || cfg!(debug_assertions) {
                report.record(0,false,REPORT && row.changed,false);
            }
            return Ok(raw[..row.length as usize].to_vec())
        }
