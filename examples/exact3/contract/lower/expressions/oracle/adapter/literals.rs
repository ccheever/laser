// Only the empty-scope evaluator uses this closed subset. Check the entire
// input before interning even the first string. No retry through Rust.
fn literal_body(l:&mut Lowerer<'_>, root:&contract_syntax::Expr) -> Option<exact_plan::Code> {
    let (mut rows,edges,strings)=crate::expr::document::project(root)?;
    let checked=contract_types::infer(root,&Scope::default(),&l.types.shapes).ok()?;
    let mut loan=crate::expr::Loan::default();
    let ty=loan.lend(&checked);
    let node=u32::try_from(rows.len()/5-1).unwrap();
    for (i,text) in strings {rows[i]=l.b.str(&text).0;}
    let mut body=vec![0;rows.len()*4+1];
    let emit=|code_id,scratch:&mut [u8],admitted:&[u8]|{
        cl_ffi::cl_expr_typed(1,0,node,ty,0,u32::MAX,u32::MAX,code_id,false,
                             &loan.types,&rows,&edges,scratch,admitted).unwrap()
    };
    let result=emit(u32::MAX,&mut body,&[]);
    assert_eq!(result>>32,u64::from(ty));
    let size=result as u32 as usize;
    assert!(size>0 && size<=body.len());
    body.truncate(size);
    let code=l.b.expressions_body(body.clone());
    let mut scratch=vec![0;size];
    let admitted=emit(code.offset,&mut scratch,&body);
    let answer=exact_plan::Code{offset:(admitted>>32) as u32,len:admitted as u32};
    assert_eq!(answer,code);
    Some(answer)
}
