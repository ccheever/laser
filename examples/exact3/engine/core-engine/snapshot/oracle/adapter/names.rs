fn snapshot_name<'a>(rows:impl Iterator<Item=(bool,&'a str)>,name:&str,roots:bool)->Option<usize>{
    let mut data=vec![];
    let mut names=vec![];
    for (owner,text) in rows {
        data.extend([u32::from(owner),names.len() as u32,text.len() as u32]);
        names.extend_from_slice(text.as_bytes());
    }
    let id=snapshot_abi::snapshot::ce_snapshot_named(&data,&names,name.as_bytes(),roots).unwrap();
    Some(id.checked_sub(1)? as usize)
}

