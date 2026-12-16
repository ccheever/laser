fn preparation(file:&File){
    let s=Span::point(4,1);
    let id=|name:&str|Expr::Ident(name.into(),s);
    let node=|name:&str,args|Node::Use{name:name.into(),args,children:vec![],span:s};
    let attr=|name:&str,value|Attr{name:name.into(),value,span:s,written:true};
    let param=|name:&str,ty|Param{name:name.into(),ty:Some(ty),span:s};
    let mut f=file.clone();
    f.components[1].resources.clear();
    f.components[1].view.clear();
    f.components[1].props.push(param("callback",TypeExpr::Action(None,s)));
    one(32,&f.components[1],Vec::from_iter(value_names(&f.components[1])));
    f.components[1].props.pop();
    for name in ["absent","App","Child"]{
        let mut d=Doc::new();
        let x=d.put(&f);
        let y=d.text(name);
        let expected=f.components.iter().position(|c|c.name==name).map_or(0,|i|i as u32+1);
        check(53,d,x,y,0,expected);
    }
    for name in ["absent","App"]{
        let n=node(name,vec![]);
        f.components[0].view=vec![n.clone()];
        let (_,errors)=inline::expand_checked(&f,true);
        let mut d=Doc::new();
        let x=d.put(&n);
        let fields=[d.put(&f),d.list(&["App".to_string()]),0,d.row(1,0,&[]),0];
        let y=d.row(0,0,&fields);
        let z=d.row(1,0,&[]);
        check(50,d,x,y,z,errors);
    }
    for mode in 0..5{
        let c=&mut f.components[1];
        c.injects.clear();
        if mode==1 || mode==2{c.injects.push(param("data",TypeExpr::Infer(s)));}
        if mode==2{c.injects.push(param("other",TypeExpr::Infer(s)));}
        let arg=match mode{3=>Some(Expr::Call("next".into(),vec![],s)),4=>Some(Expr::None(s)),_=>None};
        let n=node("Child",arg.clone().map(|e|attr("active",e)).into_iter().collect());
        f.components[0].view=vec![n.clone()];
        let (ex,errors)=inline::expand_checked(&f,true);
        for op in [54,55]{
            let mut d=Doc::new();
            let file=d.put(&f);
            let x=d.at(d.at(file,26),1);
            let y=d.put(&n);
            let vals=[d.at(d.at(x,1),0),0,d.put(&arg)];
            let job=d.row(0,0,&vals);
            let jobs=d.row(1,0,&[job]);
            let empty=d.row(1,0,&[]);
            let errs=d.row(1,0,&[]);
            let z=d.row(0,0,&[jobs,empty,0,errs,0,empty,1,0,1,file,empty]);
            if op==54 {check(op,d,x,y,z,errors.clone());}
            else{check(op,d,x,y,z,ex.thunks.clone());}
        }
    }
    let fields=vec![id("a"),Expr::NamedArg("k".into(),Box::new(id("b")),s)];
    for key in ["dataTransfer","surface"]{
        let a=attr(key,Expr::Call("head".into(),fields.clone(),s));
        let mut projected=Vec::new();
        map_attr_value(&a,|e|{projected.push(e.clone());e.clone()});
        let elem=Node::Element{tag:"text".into(),positional:vec![],attrs:vec![a],children:vec![],instance:0,span:s};
        one(51,&elem,projected);
    }
    let when=id("condition");
    let section=Node::Section{name:"body".into(),attrs:vec![],when:Some(when.clone()),body:vec![],span:s};
    one(51,&section,vec![when]);
    f.components[1].injects.clear();
    f.components[1].props.clear();
    f.components[1].actions.push(Action{name:"done".into(),params:vec![],requires:vec![],body:vec![],span:s});
    f.components[1].mutations.push(MutationDecl{name:"save".into(),shape:TypeExpr::Infer(s),mode:MutationMode::Newest,refreshes:vec![],then:Some(("done".into(),s)),span:s});
    f.components[0].view=vec![node("Child",vec![])];
    let (expanded,errors)=inline::expand_checked(&f,true);
    assert!(errors.is_empty(),"{errors:?}");
    let mut d=Doc::new();
    let root=d.put(&expanded.root);
    let mut rows=vec![];
    for inst in &expanded.instances{
        let p=[d.text(&inst.component),0,0];
        rows.push(d.row(119,0,&p));
    }
    let instances=d.row(1,0,&rows);
    let indexes=d.put(&expanded.action_instances);
    let x=d.row(115,0,&[root,0,0,instances,0,0,indexes]);
    let expected:Vec<(String,String)>=expanded.component_actions().map(|(i,n)|(i.component.clone(),n.to_owned())).collect();
    check(52,d,x,0,0,expected);
    let mut d=Doc::new();
    let c=&f.components[1];
    let x=d.put(c);
    let vals=[d.text("done"),d.put(&Expr::Call("done#1".into(),vec![],s))];
    let pair=d.row(0,0,&vals);
    let subst=d.row(1,0,&[pair]);
    let empty=d.row(1,0,&[]);
    let args=[1,d.put(&Vec::from_iter(names(c,1))),subst,d.put(&s),0,empty,empty,empty,empty,empty];
    let y=d.row(1,0,&args);
    check(26,d,x,y,4,expanded.root.mutations);
}
