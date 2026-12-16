    let actions:Vec<_>=plan.actions.iter().map(|a|k::WebMutationCode{
        kind:0,id:0,offset:a.body.offset,length:a.body.len}).collect();
    let mut names=Vec::new();
    let ends:Vec<u32>=plan.strings.iter()
        .chain(plan.facts.app_module.exports.iter().map(String::as_str))
        .map(|s|{names.extend_from_slice(s.as_bytes());names.len().try_into().unwrap()}).collect();
    let mut error=[0;64];
    let n=k::web_mutation_actions(&plan.code,&actions,writes,&names,&ends,
        plan.strings.len().try_into().unwrap(),&mut error).unwrap();
    if n<=-100{return Err(std::str::from_utf8(&error[..(-100-n) as usize]).unwrap().to_string());}
    let flags=k::checked(n)?;
    Ok((flags&1!=0,flags&2!=0))
