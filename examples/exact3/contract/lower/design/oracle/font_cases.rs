#[test]
fn design_font_snapshots() {
    let file=contract_syntax::File::default();
    let declared=Arc::new(Declared::default());
    let names=["color","font-family","font-weight","font-style","font","font-size","Font","é"];
    for children in [false,true] {
        for group in [vec![],vec![0,2,4,5],vec![3,2,3],vec![1,3,2,1,7],vec![8,1]] {
            let attrs:Vec<_>=group.into_iter().enumerate().map(|(i,k)|{
                let span=Span::point(i as u32+1,2);
                let name=names.get(k).unwrap_or(&"class").to_string();
                let value=if name=="class" {Expr::Ident("missing".into(),span)}else{Expr::Str("ink".into(),span)};
                Attr{name,value,span,written:true}
            }).collect();
            let snapshot=Fonts::of(&file,&attrs,children,&declared);
            let within=snapshot.as_ref().is_some_and(|s|s.attrs.iter().any(|a|a.name=="font-family"));
            let actions:Vec<u32>=names.iter().map(|n|if !font_row(n){0}else if snapshot.is_some(){1}else{2}).collect();
            let positions:Vec<_>=snapshot.iter().flat_map(|s|s.attrs.iter().map(|a|a.span.line-1)).collect();
            let original:Vec<_>=attrs.iter().map(|a|a.name.as_str()).collect();
            let frame=snapshot.as_ref().map(|s|s.children);
            println!("DESIGN {}",serde_json::json!(["font_frame",children,original,frame,within,positions,names,actions]));
        }
    }
}
