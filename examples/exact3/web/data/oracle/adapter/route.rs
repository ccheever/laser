    let package=manifest["rust"]["module"]["package"].as_str();
    let route=k::web_data_specialize(names.len() as u32,package.is_some(),
        compiled.mutations.len() as u32,u64::MAX).unwrap();
    #[cfg(test)]
    data_trace(match route {0=>"no-source",1=>"rust",3=>"module",_=>unreachable!()});
    if route==0 {return Ok(None)}
    let name=names[0].as_str();
    if route==1 {
        let package=package.unwrap();
