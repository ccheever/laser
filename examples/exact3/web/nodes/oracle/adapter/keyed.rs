    let mut quoted=String::new();
    let mut ends=Vec::new();
    for literal in &literals {
        quoted.push_str(&crate::resource::quote(literal));
        ends.push(u32::try_from(quoted.len()).unwrap());
    }
    let mut edges=[0;2];
    match crate::webnodes_k::ffi::web_nodes_keyed(value.as_bytes(),key.as_bytes(),quoted.as_bytes(),&ends,&mut edges).unwrap(){
        1=>Some((literals[edges[0] as usize].clone(),literals[edges[1] as usize].clone())),
        0=>None,
        _=>unreachable!(),
    }
}
