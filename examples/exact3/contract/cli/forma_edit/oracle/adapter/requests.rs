fn field(v:&Value,key:&str,needed:bool)->Result<Option<String>,Value>{
    use crate::fe_packet::{pack,Reader};
    let mut s=Vec::new();
    pack(&mut s,v);
    let bytes=crate::fe_packet::try_write(s.len(),|dst|crate::fe::cli_edit_field(&s,key.as_bytes(),needed,dst)).map_err(|message|serde_json::json!({"message":message}))?;
    Ok(Reader::result(&bytes)?.opt())
}
pub(crate) fn optional(v:&Value,key:&str)->Result<Option<String>,Value>{field(v,key,false)}
pub(crate) fn required(v:&Value,key:&str)->Result<String,Value>{Ok(field(v,key,true)?.unwrap())}
pub(crate) fn seen_files(request:&Value,key:&str)->Result<BTreeMap<String,String>,Value>{
    use crate::fe_packet::{pack,Reader};
    let mut s=Vec::new();
    pack(&mut s,request);
    let bytes=crate::fe_packet::try_write(s.len(),|dst|crate::fe::cli_seen_files(&s,key.as_bytes(),dst)).map_err(|message|serde_json::json!({"message":message}))?;
    let mut r=Reader::result(&bytes)?;
    let mut out=BTreeMap::new();
    while !r.0.is_empty(){out.insert(r.string(),r.string());}
    Ok(out)
}
pub(crate) fn files_json(files:&[(String,String,String)])->Value{
    use crate::fe_packet::{files as pack,Reader,write};
    let s=pack(files);
    let bytes=write(s.len(),|dst|crate::fe::cli_files_json(&s,dst));
    let mut r=Reader::result(&bytes).unwrap();
    let mut out=serde_json::Map::new();
    while !r.0.is_empty(){out.insert(r.string(),Value::String(r.string()));}
    Value::Object(out)
}
