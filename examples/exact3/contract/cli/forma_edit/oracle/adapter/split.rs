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
        let op=match r.byte(){
            0=>{rest.push(v.clone());continue}
            1=>ContractOp::SetState{style:r.string(),state:r.string(),row:r.string(),value:r.string()},
            2=>ContractOp::UnsetState{style:r.string(),state:r.string(),row:r.string()},
            3=>{
                let (row,state,value)=(r.string(),r.opt(),r.string());
                match (r.opt(),state){
                    (Some(style),Some(state))=>ContractOp::SetState{style,state,row,value},
                    (Some(style),None)=>ContractOp::SetStyleRow{style,row,value},
                    (None,state)=>ContractOp::SetRowAt(crate::forma_rows::AtRow{line:r.word(),col:r.word(),sha256:r.string(),row,state,value})
                }
            }
            4=>ContractOp::AddParam(crate::forma_param_lines::ParamLine{component:r.string(),name:r.string(),kind:r.string(),default:r.string(),attrs:r.pairs()}),
            5=>ContractOp::RemoveParam{component:r.string(),name:r.string()},
            _=>panic!("invalid K tag"),
        };
        out.push((r.opt(),op));
    }
    assert!(r.0.is_empty());
    Ok((Value::Array(rest),out))
}
