    let declarations=cur.design.tokens.iter().zip(&cur.tokens).map(|(t,v)|json!([t.name.value,v.name,v.role])).collect::<Vec<_>>();
    let queries=names.iter().map(|name|json!([name,first_of.get(name.as_str()).is_some_and(|t|t["$extensions"]["exact"]["overrides"].is_string())])).collect::<Vec<_>>();
    let data=refs::tape(&json!([declarations,queries]));
    let mut ids=vec![0;names.len()];
    let n=laser_forma::forma_export_declarations(&data,&mut vec![0;data.len()],&mut vec![0;18*declarations.len()+3],&mut ids).unwrap();
    assert_eq!(n as usize,names.len());
    let indices=names.iter().zip(ids).map(|(name,id)|(name.as_str(),(id as usize).checked_sub(1))).collect::<HashMap<_,_>>();
