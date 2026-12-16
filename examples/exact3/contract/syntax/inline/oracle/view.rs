fn views(file:&File,nodes:&[Node]){
    let s=Span::at(6,3,5,2);
    let attr=|name:&str,value|Attr{name:name.into(),value,span:s,written:true};
    let elm=|attrs,children|Node::Element{tag:"input".into(),positional:vec![Expr::Ident("switch".into(),s)],attrs,children,span:s,instance:48};
    let panel=elm(vec![attr("role",Expr::Str("tabpanel".into(),s))],vec![nodes[7].clone()]);
    let nav=elm(vec![attr("navigationKey",Expr::None(s)),attr("navigationBack",Expr::Bool(true,s))],vec![panel]);
    let set=BTreeSet::from(["Child".to_owned()]);
    let mut list=nodes.to_vec();
    list.push(nav);
    list.push(Node::Hole(s));
    list.push(Node::Empty(s));
    // The fill references in this fixture are for the slot tests.
    // Replace only those leaves here, where there is no surrounding use.
    if let Node::MatchArms{arms,..}=&mut list[0]{arms[0].body=vec![nodes[7].clone()];}
    if let Node::When{otherwise,..}=&mut list[1]{*otherwise=vec![Node::Hole(s)];}
    if let Node::Section{body,..}=&mut list[6]{*body=vec![nodes[7].clone()];}
    for node in list{
        let mut f=file.clone();
        f.components[1].slot=true;
        f.components[1].view=vec![Node::Children{span:s}];
        f.components[0].view=vec![node];
        let (expanded,errors)=inline::expand_checked_selective(&f,true,&set);
        assert!(errors.is_empty(),"{errors:?}");
        let mut d=Doc::new();
        let x=d.list(&f.components[0].view);
        let compiled=d.put(&vec!["Child".to_owned()]);
        let y=d.row(0,0,&[0,1,1,compiled,0,0]);
        let empty=d.row(1,0,&[]);
        let z=d.row(0,0,&[0,0,empty,empty,empty,0]);
        check(38,d,x,y,z,expanded.root.view);
    }
}
