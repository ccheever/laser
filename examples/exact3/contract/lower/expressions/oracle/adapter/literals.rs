// Only the empty-scope evaluator uses this closed subset. Check the entire
// input before interning even the first string. No retry through Rust.
fn literal_body(l:&mut Lowerer<'_>, root:&contract_syntax::Expr) -> Option<exact_plan::Code> {
    use contract_syntax::Expr;
    let mut stack=vec![(root,false)];
    let mut rows=vec![];
    let mut edges=vec![];
    let mut pending=vec![];
    let mut strings=vec![];
    while let Some((e,done))=stack.pop() {
        if !done {
            stack.push((e,true));
            match e {
                Expr::Number(..)|Expr::Bool(..)|Expr::None(..)|Expr::Str(..)=>{}
                Expr::Some(a,_)|Expr::Unary(_,a,_)=>stack.push((a,false)),
                Expr::List(items,_)=>stack.extend(items.iter().rev().map(|a|(a,false))),
                Expr::Binary(_,a,b,_)=>{stack.push((b,false)); stack.push((a,false));}
                Expr::Ternary(a,b,c,_)=>{stack.push((c,false));stack.push((b,false));stack.push((a,false));}
                _=>return None,
            }
            continue;
        }
        let (tag,n,lo,hi)=match e {
            Expr::Number(x,_) => (0,0,x.to_bits() as u32,(x.to_bits()>>32) as u32),
            Expr::Str(s,_) => {strings.push((rows.len()+3,s)); (1,0,0,0)}
            Expr::Bool(x,_) => (3,0,u32::from(*x),0),
            Expr::None(_) => (4,0,0,0),
            Expr::List(items,_) => (5,items.len(),0,0),
            Expr::Some(..) => (6,1,0,0),
            Expr::Unary(op,..) => (12,1,*op as u32,0),
            Expr::Binary(op,a,_,_) => {
                let is_string=if *op as u32==0 {
                    contract_types::infer(a,&Scope::default(),&l.types.shapes).ok()?.is_string()
                } else {false};
                (13,2,*op as u32,u32::from(is_string))
            }
            Expr::Ternary(..) => (14,3,0,0),
            _=>unreachable!(),
        };
        let id=u32::try_from(rows.len()/5).unwrap();
        rows.extend([tag,u32::try_from(edges.len()).unwrap(),u32::try_from(n).unwrap(),lo,hi]);
        edges.extend(pending.drain(pending.len()-n..));
        pending.push(id);
    }
    let checked=[contract_types::infer(root,&Scope::default(),&l.types.shapes).ok()?];
    for (i,text) in strings {rows[i]=l.b.str(text).0;}
    let mut body=vec![0;rows.len()*4+1];
    let emit=|code_id,scratch:&mut [u8],admitted:&[u8]|{
        cl_ffi::cl_expr_typed(1,0,pending[0],0,0,u32::MAX,u32::MAX,code_id,false,
                             &rows,&edges,scratch,admitted).unwrap()
    };
    let result=emit(u32::MAX,&mut body,&[]);
    let _checked=&checked[(result>>32) as usize];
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
