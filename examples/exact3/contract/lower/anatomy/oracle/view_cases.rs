fn view_cases() {
    for mask in 0..64 {
        let tag = if mask&1==0 {"text"} else {"box"};
        let label = if mask&2==0 {"\"home\""} else {"selected"};
        let extra = if mask&4==0 {"away"} else {"home"};
        let body = format!("component Card\n  view\n    column\n      for selected in [\"a\"] key=selected\n        if true\n          {tag} selected id={label}\n        else\n          text \"x\" id=\"{extra}\"\n      Box()\n        text \"other\" id=\"away\"\n");
        let mut file=contract_syntax::parse(&body).unwrap();
        let mut nodes=std::mem::take(&mut file.components[0].view);
        if mask&8!=0 {
            nodes=vec![Node::Let {name:"outer".into(),value:Expr::None(Span::default()),
                body:nodes,span:Span::default()}];
        }
        if mask&16!=0 {
            nodes.push(Node::Element {tag:"text".into(),attrs:vec![Attr {
                name:"id".into(),value:Expr::Str("home".into(),Span::default()),
                span:Span::default(),written:true,
            }],positional:vec![],children:vec![],span:Span::default(),instance:0});
        }
        if mask&32!=0 { nodes.push(Node::Empty(Span::default())); }
        let mut v = AnatomyView::new(&nodes);
        let mut labels=Labels::new();
        texts_by_id(&nodes,&mut Vec::new(),&mut labels);
        for name in ["home","away","absent"] {
            let key=v.name(name);
            let mut want=Vec::new();
            if let Some(Some((expr,bound)))=labels.get(name) {
                let index=v.nodes.iter().position(|node| match node {
                    Some(Node::Element {positional,..}) => positional.first().is_some_and(|p| std::ptr::eq(p,*expr)),
                    _=>false,
                }).unwrap();
                want.push(index as u32);
                want.extend(bound.iter().map(|s|v.name(s)));
            }
            println!("label\t{:?}\t{:?}\t{key}\t{want:?}",v.data,v.payload);
        }
    }
}
