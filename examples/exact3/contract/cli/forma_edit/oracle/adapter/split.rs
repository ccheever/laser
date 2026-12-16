pub(crate) fn split(ops:&Value)->Result<(Value,Vec<Named>),Value>{
    use crate::fe_packet::{Reader,pack};
    let mut args=Vec::new();
    pack(&mut args,ops);
    let bytes=crate::fe_packet::try_write(args.len(),|dst|crate::fe::cli_split(&args,dst)).map_err(|message|serde_json::json!({"message":message}))?;
    let mut r=Reader::result(&bytes)?;
    if r.0==[255] {return Ok((ops.clone(),vec![]))}
    let mut rest=Vec::new();
    let mut out=Vec::new();
    for v in ops.as_array().unwrap(){
        let kind=r.byte();
        if kind==0 {rest.push(v.clone());continue}
        let op=ContractOp::read(&mut r,kind)?;
        out.push((r.opt(),op));
    }
    assert!(r.0.is_empty());
    Ok((Value::Array(rest),out))
}
