    let slots: Vec<_> = plan.mutations.iter().map(|m| m.slot.0).collect();
    let module = &plan.facts.app_module;
    let sources: Vec<_> = plan.strings.iter().enumerate()
        .filter(|(_,s)|module.enabled() && module.has_source(s))
        .map(|(i,_)|u32::try_from(i).unwrap()).collect();
    let mut code=Vec::new();
    let mut longest=0;
    let ends:Vec<u32>=plan.actions.iter().map(|row|{
        let body=plan.code(row.body);
        longest=longest.max(body.len());
        code.extend_from_slice(body);
        code.len().try_into().unwrap()
    }).collect();
    let mut error=[0;64];
    let n=k::web_mutation_actions(&code,&ends,&slots,&sources,&mut vec![0;longest],
        &mut vec![0;longest],&mut vec![0;longest],&mut error).unwrap();
    if n<=-100{return Err(std::str::from_utf8(&error[..(-100-n) as usize]).unwrap().to_string());}
    let flags=k::checked(n)?;
    Ok((flags&1!=0,flags&2!=0))
