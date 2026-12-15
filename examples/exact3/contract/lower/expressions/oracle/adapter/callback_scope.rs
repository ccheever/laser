    let direction=match rest.first(){Some(Expr::Str(s,_))=>s.as_bytes(),_=>&[]};
    let descending=cl_ffi::cl_expr_sort_direction(u32::try_from(rest.len()).expect("sort argument count"),direction).unwrap();
    if descending==u32::MAX {return err("lower-sort-direction",limit_message(4,0,""),callback.span())}
    callback_call(l,asm,43,descending,list,callback,scope,locals)
}

fn callback_call(l:&mut Lowerer<'_>,asm:&mut Asm,tag:u32,direction:u32,
                 list:&Expr,callback:&Expr,scope:&Scope,locals:&mut u16)->Result<Ty,LowerError>{
    let listed=compile(l,asm,list,scope,locals)?;
    let arrow=if let Expr::Arrow{params,body,..}=callback{Some((params,body))}else{None};
    let argc=arrow.map_or(0,|(params,_)|u32::try_from(params.len()).expect("arrow parameter count"));
    let mut slots=[0;5];
    let mut code=[0;32];
    let request=cl_ffi::cl_expr_callback_scope(tag,(*locals).into(),argc,direction,arrow.is_some(),&mut slots,&mut code).unwrap();
    let kind=request>>32;
    let value=request as u32;
    match kind {
        1|2=>{},
        3|6=>{
            *locals=u16::try_from(value).unwrap();
            return err(crate::OPERAND_LIMIT,limit_message(3,value as usize,""),
                       if kind==3 {list.span()} else {callback.span()})
        }
        4=>return err("lower-arrow-position","a callback is an arrow function",callback.span()),
        5=>return err("lower-arrow-parameters","a callback takes the item and its index",callback.span()),
        _=>panic!("invalid callback projection")
    }
    let (params,body)=arrow.unwrap();
    let [base,inside,exit,op,split]=slots;
    asm.expressions_append(&code[..split as usize]);
    let end=asm.label();
    asm.each_item(Opcode::from_wire(u8::try_from(op).unwrap()).unwrap(),end);
    *locals=u16::try_from(inside).unwrap();
    let item=match &listed {Ty::List(item)|Ty::BoundedList(item,_) => (**item).clone(), _=>Ty::Unknown};
    let mut inner=scope.clone();
    inner.push(params.iter().zip([item,Ty::Number]).enumerate().map(|(i,(p,t))|
        (p.clone(),Ref::Local(base+u32::try_from(i).unwrap()),t)).collect());
    let result=compile(l,asm,body,&inner,locals);
    *locals-=u16::try_from(inside-exit).unwrap();
    let result=result?;
    asm.place(end);
    asm.expressions_append(&code[split as usize..value as usize]);
    Ok(if kind==1 {Ty::List(Box::new(result))} else {listed})
}
