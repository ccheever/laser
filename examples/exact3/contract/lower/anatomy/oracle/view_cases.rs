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
        if mask&32!=0 { nodes.push(nodes[0].clone()); }
        let mut v = AnatomyView::new(&nodes);
        let mut spans=Vec::new();
        element_spans(&nodes,&mut spans);
        let mut expected=Vec::new();
        for n in Node::walk(&nodes) {
            if let Node::Element {..}=n {
                expected.push(v.nodes.iter().position(|p| p.is_some_and(|k|std::ptr::eq(k,n))).unwrap() as u32);
            }
        }
        assert!(expected.iter().map(|&id|v.nodes[id as usize].unwrap().span()).eq(spans.iter().copied()));
        println!("elements\t{:?}\t{:?}\t{}\t{expected:?}",v.data,v.payload,u32::MAX);
        for s in [spans[0],Span::default()] {
            let key=v.span(s);
            let want:Vec<_>=element(&nodes,s).into_iter().map(|(tag,_,_)| {
                v.nodes.iter().position(|p|matches!(p,Some(Node::Element{tag:t,..}) if std::ptr::eq(t.as_str(),tag))).unwrap()
            }).collect();
            println!("elements\t{:?}\t{:?}\t{key}\t{want:?}",v.data,v.payload);
        }
        for name in ["Box","box","text","Missing"] {
            let key=v.name(name);
            println!("uses\t{:?}\t{:?}\t{key}\t{}",v.data,v.payload,u32::from(uses(&nodes,name)));
        }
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
