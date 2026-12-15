fn dt_expr(e:&Expr)->(u32,u64) {
    match e {
        Expr::Number(..)=>(1,0),
        Expr::Str(..)=>(2,0),
        Expr::Bool(..)=>(3,0),
        Expr::Template(..)=>(4,0),
        Expr::Member(..)=>(5,0),
        Expr::Call(_,args,_)=>(6,args.len() as u64),
        Expr::RecordUpdate{fields,..}=>(7,fields.len() as u64),
        Expr::Binary(BinOp::Eq,..)=>(8,0),
        Expr::Binary(BinOp::Ne,..)=>(9,0),
        _=>(0,0),
    }
}
fn applies(kind:Kind,e:&Expr,role:Role)->bool {
    let (tag,n)=dt_expr(e);
    crate::dt_ffi::dt_types_applies(kind as u32,tag,role as u32,n).unwrap()
}
fn other_literal(e:&Expr,rng:&mut Rng)->Expr {
    let span=e.span();
    match crate::dt_ffi::dt_types_literal(&mut rng.0,dt_expr(e).0).unwrap(){
        1=>Expr::Number(7.0,span),
        2=>Expr::Str("zz".into(),span),
        3=>Expr::Bool(true,span),
        _=>unreachable!(),
    }
}
