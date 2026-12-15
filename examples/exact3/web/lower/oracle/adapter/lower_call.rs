fn call(_: &Plan, f: Stdlib, args: Args) -> Expr {
    fn project(arg:Option<&Rc<Expr>>)->(u32,&str,u64) {
        match arg.map(Rc::as_ref) {
            Some(Expr::Text(s))=>(1,s,0),
            Some(Expr::Number(x))=>(0,"",x.to_bits()),
            Some(Expr::Bool(v))=>(2,"",*v as u64),
            _=>(255,"",0)
        }
    }
    let (a,s,_)=project(args.first());
    let (b,t,x)=project(args.get(1));
    let (c,_,y)=project(args.get(2));
    let ([tag,bits],text)=fold_words(f as u32,[a,b,c],s,t,x,y);
    match tag {
        0=>Expr::Number(f64::from_bits(bits)),
        1=>Expr::Text(text),
        2=>Expr::Bool(bits!=0),
        5=>Expr::Function(f,args),
        _=>panic!("invalid fold result")
    }
}
