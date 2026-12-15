fn pairs(request:&Value)->Result<Vec<Pair>,Value>{
    use crate::fe_packet::{pack,Reader};
    let mut s=Vec::new();
    pack(&mut s,request);
    let bytes=crate::fe_packet::try_write(s.len(),|dst|crate::fe::cli_history_pairs(&s,dst)).map_err(|message|serde_json::json!({"message":message}))?;
    let mut r=Reader::result(&bytes)?;
    let mut out=Vec::new();
    while !r.0.is_empty(){out.push((r.string(),r.opt(),r.opt()));}
    Ok(out)
}
