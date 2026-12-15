    let mut meta=[0];
    let top=stack.last().map(|v|v.js.as_bytes()).unwrap_or_default();
    let js=crate::expr_k::write(|dst|
        crate::expr_k::web_expr_finish(schedule,stack.len().try_into().unwrap(),!choices.is_empty(),
            !joins.is_empty(),statements.as_bytes(),top,&mut meta,dst).unwrap()).unwrap();
    match meta[0] {
        0=>Ok(entry(js,false)),
        1=>{let mut result=stack.pop().unwrap();result.js=js;Ok(result)}
        2=>Err(js),
        _=>unreachable!()
    }
}
