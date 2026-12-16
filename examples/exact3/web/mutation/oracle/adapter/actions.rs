    let view=mutation_view::view(plan);
    let mut names=Vec::new();
    let ends:Vec<u32>=plan.facts.app_module.exports.iter()
        .map(|s|{names.extend_from_slice(s.as_bytes());names.len().try_into().unwrap()}).collect();
    let mut error=[0;64];
    let n=k::web_mutation_actions(&plan.code,&view.actions,writes,&view.strs,&view.text,
        &names,&ends,&mut error).unwrap();
    if n<=-100{return Err(std::str::from_utf8(&error[..(-100-n) as usize]).unwrap().to_string());}
    let flags=k::checked(n)?;
    Ok((flags&1!=0,flags&2!=0))
