    let i=st_k::st_command_split(path.as_bytes()).unwrap() as usize;
    if i==0{return missing()}
    let (name,command)=(&path[..i-1],&path[i..]);
