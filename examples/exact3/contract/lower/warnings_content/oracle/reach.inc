// Explicit adapter coverage for entries the stock Cargo suites can miss.
// Run separately so the stock test and call counts remain comparable.
#[test]
fn wc_live_entries(){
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
