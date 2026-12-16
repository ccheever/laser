#[test]
fn design_view_provider() {
    let span=Span::point(1,1);
    let element=|children|Node::Element{tag:"view".into(),positional:vec![],attrs:vec![],children,span,instance:0};
    let branch=Node::When{tag:0,cond:Expr::Ident("ok".into(),span),
        then:vec![element(vec![Node::Hole(span)])],otherwise:vec![],span};
    for nodes in [vec![],vec![Node::Empty(span)],vec![element(vec![])],
        vec![branch.clone(),element(vec![branch]),Node::Hole(span)]] {
        let (data,items)=design_forest(&nodes);
        let slot=|n:&Node|items.iter().position(|x|x.is_some_and(|v|std::ptr::eq(n,v))).unwrap();
        let all:Vec<_>=Node::walk(&nodes).map(slot).collect();
        let mut order_map=std::collections::HashMap::new();
        order(&nodes,&mut order_map);
        let mut elements:Vec<_>=items.iter().flatten().filter_map(|&n|
            order_map.get(&(n as *const Node as usize)).map(|&i|(i,slot(n)))).collect();
        elements.sort();
        let only:Vec<_>=elements.iter().map(|p|p.1).collect();
        let mut addresses_set=HashSet::new();
        for node in &nodes {addresses(node,&mut addresses_set);}
        assert_eq!(addresses_set.len(),all.len());
        println!("DESIGN {}",serde_json::json!(["walk",data,all,only]));
    }
    for own in [vec![],vec![0],vec![1,1],vec![0,1,2]] {
        let attr=|key:u32,i|Attr{name:key.to_string(),value:Expr::Str("x".into(),span),span:Span::point(i,1),written:true};
        let names=[0,1,1,2,0];
        let rows:Vec<_>=names.iter().enumerate().map(|(i,&k)|attr(k,i as u32+1)).collect();
        let mut attrs=vec![Attr{name:"class".into(),value:Expr::Ident("A".into(),span),span,written:true}];
        attrs.extend(own.iter().map(|&k|attr(k,99)));
        let result=crate::class::rows(&attrs,&|_|Some(&rows),&[]).unwrap().unwrap().1;
        let indices:Vec<_>=result.iter().map(|a|rows.iter().position(|r|r==a).unwrap()).collect();
        let mut explicit=vec![3];
        explicit.extend(own);
        println!("DESIGN {}",serde_json::json!(["classrows",names,explicit,indices]));
    }
}
