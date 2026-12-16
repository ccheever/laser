// Only the empty-scope evaluator uses this closed subset. Check the entire
// input before interning even the first string. No retry through Rust.
fn literal_body(l:&mut Lowerer<'_>, root:&contract_syntax::Expr) -> Option<exact_plan::Code> {
    let (mut rows,edges,strings)=crate::expr::document::project(root)?;
    let checked=contract_types::infer(root,&Scope::default(),&l.types.shapes).ok()?;
    let mut loan=crate::expr::Loan::default();
    let ty=loan.lend(&checked);
    let node=u32::try_from(rows.len()/5-1).unwrap();
    for (i,text) in strings {rows[i]=l.b.str(&text).0;}
    let body=vec![0;rows.len()*4+1];
    Some(l.b.expressions_admit(body,|scratch,pool,spans| {
        cl_ffi::cl_expr_typed(1,0,node,ty,0,u32::MAX,u32::MAX,0,false,
                              &loan.types,&rows,&edges,scratch,pool,spans).unwrap()
    }))
}
