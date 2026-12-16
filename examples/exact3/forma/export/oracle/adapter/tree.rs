fn tree(rows:Vec<(&str,Value)>)->Result<Value,Vec<Diagnostic>> {
    let mut ids=vec![0;2*rows.len()];
    let raw=refs::tape(&Value::Array(rows.into_iter().map(|(name,v)|Value::Array(vec![Value::String(name.to_owned()),v])).collect()));
    let mut frames=vec![0;(raw.len()*2).min(u32::MAX as usize)];
    let out=refs::receive(|dst|laser_forma::forma_export_tree(&raw,&mut ids,&mut frames,dst).unwrap());
    let mut at=4;
    match crate::import::json_at(&out,&mut at){
        Value::Object(m)=>crate::budget::tree(m),
        _=>unreachable!()
    }
}
