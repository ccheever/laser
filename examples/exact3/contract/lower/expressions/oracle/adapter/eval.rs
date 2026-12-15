    let mut cursor = [0;5];
    let mut items = vec![0;flags.len()*3];
    let mut failed = vec![0;flags.len()];
    let mut codes = Vec::new();
    let mut errors = Vec::new();
    let (mut reply, mut value) = (0,0);
    let scope = Scope::default();
    loop {
        let request=cl_ffi::cl_compile_assert_plan(&flags,&mut cursor,&mut items,&mut failed,
            reply,value,l.locale.is_some(),matches!(l.format,Some(Some(_)))).unwrap();
        let row=request as u32 as usize;
        match request>>32 {
            side @ (1 | 2) => {
                let expr=expression(row,side);
                match l.expr_code(expr,&scope,0) {
                    Ok(code)=>{
                        value=u32::try_from(codes.len()).unwrap();
                        codes.push(code);
                        reply=1;
                    }
                    Err(e)=>{
                        value=u32::try_from(errors.len()).unwrap();
                        errors.push(e);
                        reply=2;
                    }
                }
            }
            3 => {l.bake_texts().map_err(|e|vec![e])?; break}
            4 => break,
            5 => return Err(failed[..cursor[4] as usize].iter().map(|&id|errors[id as usize].clone()).collect()),
            6 => return Ok(None),
            _ => panic!("invalid evaluation projection"),
        }
    }
    let items=items[..cursor[3] as usize*3].chunks_exact(3)
        .map(|item|make_item(item[0] as usize,codes[item[1] as usize],codes.get(item[2] as usize).copied())).collect();
