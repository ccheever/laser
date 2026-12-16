fn state_edit(text:&str,op:&ContractOp)->Result<String,String>{
    let file=contract_syntax::parse(text).map_err(|e|e.message)?;
    let style=op.style();
    let (header,names,attrs)=state_projection(crate::fe_packet::FeKeys::style(&file,style));
    let wire=op.wire();
    let (state,row,value)=match &wire{
        WireOp::SetState{state,row,value,..}=>(state,row,Some(value.as_str())),
        WireOp::UnsetState{state,row,..}=>(state,row,None),
        _=>unreachable!(),
    };
    let mut dst=vec![0;text.len()+64];
    loop{
        let n=crate::fe::cli_state_edit(text.as_bytes(),&names,&attrs,header,state.as_bytes(),row.as_bytes(),value.unwrap_or("").as_bytes(),value.is_some(),&mut dst).unwrap();
        return match n{
            -1 if dst.len()==u32::MAX as usize=>Err("state edit too large".into()),
            -1=>{dst.resize(dst.len().saturating_mul(2).min(u32::MAX as usize),0);continue}
            -4=>Err(format!("`{row}` in `:{state}` is written over more than one line: edit it by hand")),
            -5=>Err(format!("`{row}` in `:{state}`: its parentheses close on another line: edit it by hand")),
            -6=>Err(format!("no `style {style}` in this file")),
            -7=>Err(format!("`{row}` is no row's name")),
            -8=>Err(format!("`style {style}` has no `{row}` in `:{state}`")),
            -9=>Err("the state's block has no header".into()),
            _=>contract_syntax::fmt::format(std::str::from_utf8(&dst[..usize::try_from(n).unwrap()]).unwrap()).map_err(|e|e.message),
        }
    }
}
