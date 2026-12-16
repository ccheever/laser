// Explicit adapter coverage for entries the stock Cargo suites can miss.
// Run separately so the stock test and call counts remain comparable.
#[test]
fn wc_live_entries(){
    let node=|s|Node::Element{tag:"column".into(),attrs:vec![attr(2,"press","#")],
        children:vec![],span:s,positional:vec![],instance:0};
    let a=span(50);
    let mut b=a; b.source_id+=1;
    let mut c=a; c.end_col+=1;
    let warnings=names::refusals(&[node(a),node(a),node(b),node(c)]);
    assert_eq!(warnings.len(),3);
    assert!(warnings.iter().all(|w|w.id=="lower-press-not-control"));
    for s in [a,b,c]{assert!(warnings.iter().any(|w|w.span==s));}
    let raw="light-dark( black , #000 )";
    assert_eq!(contrast::split_light_dark(raw),Some(("black","#000")));
    assert!(contrast::same_light_dark(raw));
    let fill=Expr::Str(raw.into(),span(1));
    assert!(contrast::dark_accent_fill(&fill));
    assert_eq!(roles::applied("unrecognized  TABLIST"),Some("tablist"));
    assert!(miswiring::names_may_match(&fill,&fill));
    let entry=Expr::Member(Box::new(Expr::Ident("e".into(),span(2))),"id".into(),span(2));
    let route=el(2,"box",vec![Attr{value:entry,..attr(2,"navigationKey","")}],vec![]);
    let mut out=vec![];
    miswiring::navigation_keys(&[attr(1,"navigationKey","fixed")],&[route],None,true,&mut out);
    miswiring::image_source(Some(&Expr::Str("star".into(),span(3))),true,&mut out);
    assert_eq!(out.iter().map(|e|e.id).collect::<Vec<_>>(),["lower-navigation-key","lower-image-source"]);
}

#[test]
fn wc_payloads(){
    let key=(span(1),2,"button".to_owned());
    let mut map=TextStyles::new();
    let style=text_styles::TextStyle{native:Some(true),font:None,layout:vec![],parent_horizontal_flex:None};
    map.entry(key.clone()).or_insert(Some(style.clone()));
    assert!(map.get(&key)==Some(&Some(style)));
    assert!(wc::fits(b"assets/\xff.wav","assets/clip.wav"));
}
