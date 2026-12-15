    let mut facts=Vec::new();
    for node in body{
        let mut row=[plain(node) as u32,0,0,0];
        if let Node::When{then,otherwise,..}=node{
            row=[0,1,otherwise.iter().all(plain) as u32,then.len() as u32];
        }
        facts.extend(row);
    }
    let action=crate::shapes_bridge::emit(60,&facts,&[]);
    if let Some(e)=action.strip_prefix('E'){return Err(e.to_owned())}
    let selected=&body[action[1..].parse::<usize>().unwrap()];
    if action.starts_with('G'){
        let Node::When{then,..}=selected else{unreachable!()};
        return Ok(&then[0]);
    }
    Ok(selected)
