fn action_cases(file:&File, body:&[Stmt], all:&Expr){
    let s=Span::at(10,3,4,1);
    let attr=|name:&str,value|Attr{name:name.into(),value,span:s,written:false};
    for tabs in [true,false]{
        for children in [vec![],vec![Node::Empty(s)]]{
            for virtualized in [None,Some(Expr::Bool(true,s)),Some(Expr::Bool(false,s)),Some(Expr::None(s))]{
                let role=Expr::Typed(Box::new(Expr::Str("tabpanel".into(),s)),TypeExpr::Infer(s),s);
                let mut attrs=vec![attr("role",role)];
                if let Some(v)=virtualized{attrs.push(attr("virtualized",v));}
                let mut d=Doc::new();
                let y=d.put(&attrs);
                let z=d.put(&children);
                check(13,d,tabs.into(),y,z,is_panel(tabs,&attrs,&children));
            }
        }
    }
    let held=vec![Expr::Bool(true,s)];
    let called=BTreeMap::from([("send_now".into(),("target".into(),held.clone(),s))]);
    let mut d=Doc::new();
    let x=d.list(body);
    let pair=[d.text("send_now"),d.text("target"),d.put(&held),d.put(&s)];
    let a=d.row(0,0,&pair);
    let z=d.row(1,0,&[a]);
    let expected=call_marked(body.to_vec(),&called);
    check(30,d,x,0,z,expected.clone());
    let captures=vec![("local".to_string(),s),("second".into(),s)];
    let mut d=Doc::new();
    let x=d.put(&expected);
    let y=d.put(&captures);
    check(30,d,x,y,0,with_captures(expected,&captures));
    one(31,file,Vec::from_iter(record_constructors(file)));
    for c in &file.components{one(32,c,Vec::from_iter(value_names(c)));}
    let mut f=file.clone();
    for (name,expr) in [("late",Expr::Ident("time".into(),s)),("time",Expr::Call("now".into(),vec![],s)),("time",Expr::None(s))]{
        f.components[0].derives.push(Binding{name:name.into(),expr,span:s});
    }
    f.fns.push(FnDecl{name:"now".into(),params:vec![],ret:TypeExpr::Infer(s),body:Expr::Call("performanceNow".into(),vec![],s),span:s});
    let mut out=vec![Vec::<String>::new(),vec![]];
    for r in clock_readers(&f){match r{Reader::Call(n)=>out[0].push(n.into()),Reader::Derive(n)=>out[1].push(n.into())}}
    one(33,&f,out);
    for name in ["local","bound","gate","tpl","absent","a","flag"]{
        let mut d=Doc::new();
        let x=d.put(all);
        let y=d.put(&vec![name.to_owned()]);
        check(34,d,x,y,0,expr_mentions_free(all,&BTreeSet::from([name])));
    }
}
