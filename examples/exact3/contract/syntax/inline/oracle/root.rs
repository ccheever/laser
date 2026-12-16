fn root_cases(file:&File){
    let mut f=file.clone();
    f.components[0].view.clear();
    for c in &mut f.components{for r in &mut c.resources{r.gate=None;}}
    let (ex,errors)=inline::expand_checked(&f,true);
    assert!(errors.is_empty());
    let mut d=Doc::new();
    let x=d.put(&f);
    check(46,d,x,5,0,ex.root.states);
    let mut d=Doc::new();
    let x=d.put(&f);
    check(46,d,x,8,0,ex.root.resources);
    f.components.clear();
    let (_,errors)=inline::expand_checked(&f,true);
    one(46,&f,errors);
}
fn typed_args(expr:&Expr,file:&File){
    let s=Span::point(13,17);
    let none=Expr::None(s);
    let empty=Expr::List(vec![],s);
    let vars=vec![expr.clone(),Expr::Unary(UnOp::Not,Box::new(none.clone()),s),empty.clone(),none.clone(),Expr::Some(Box::new(none.clone()),s),
        Expr::Ident("a".into(),s),Expr::Typed(Box::new(empty),TypeExpr::Infer(s),s),
        Expr::Arrow{params:vec![],body:Box::new(none),span:s}];
    for e in &vars {one(39,e,untyped_leaf(e));}
    for ty in [TypeExpr::Named("number".into(),s),TypeExpr::Action(None,s),
        TypeExpr::Option(Box::new(TypeExpr::Enum(vec!["a".into()],s)),s),TypeExpr::List(Box::new(TypeExpr::Enum(vec!["a".into()],s)),s)]{
        let mut c=file.components[1].clone();
        c.props[0].ty=Some(ty);
        let types=BTreeMap::from([(c.name.clone(),vec![(c.props[0].name.clone(),c.props[0].ty.clone())])]);
        let mut nodes=vec![Node::Use{name:c.name.clone(),args:vars.iter().cloned().map(|value|Attr{name:c.props[0].name.clone(),value,span:s,written:false}).collect(),children:vec![],span:s}];
        let mut d=Doc::new();
        let x=d.put(&nodes);
        let row=[d.text(&c.name),d.list(&c.props)];
        let pair=d.row(0,0,&row);
        let y=d.row(1,0,&[pair]);
        ascribe_use_args(&mut nodes,&types);
        check(40,d,x,y,0,nodes);
    }
}
