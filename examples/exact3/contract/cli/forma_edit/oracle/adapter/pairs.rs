fn pairs(request:&Value)->Result<Vec<Pair>,Value>{
    use crate::fe_packet::{pack,Reader,write};
    let mut s=Vec::new();
    pack(&mut s,request);
    let bytes=write(s.len(),|dst|crate::fe::cli_history_pairs(&s,dst));
    let mut r=Reader::result(&bytes)?;
    let mut out=Vec::new();
    while !r.0.is_empty(){out.push((r.string(),r.opt(),r.opt()));}
    Ok(out)
}
