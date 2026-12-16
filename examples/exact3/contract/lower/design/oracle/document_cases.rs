#[test]
fn design_document_cases() {
    use contract_syntax::{Attr,DesignSource,Expr,Span,ThemeDecl};
    let span=Span::point(1,1);
    let source=|id,name:Option<&str>|DesignSource{path:"p".into(),home:"h".into(),
        text:"".into(),source_id:id,bindable:false,package:name.map(str::to_owned),root:None};
    for mode in 0..5 {
        let mut file=contract_syntax::parse("component App\n  view\n    text \"hello\"\n").unwrap();
        if mode==1 || mode==3 {file.design=Some(source(41,None));}
        if mode>=2 {
            let row=|name:&str,value|Attr{name:name.into(),value,span,written:true};
            let mut entries=vec![row("ink",Expr::Str("  label\u{2003}".into(),span)),
                row("skip",Expr::Bool(false,span)),row("ink",Expr::Str(" x ".into(),span))];
            if mode==3 {entries.push(row("label",Expr::Str("red".into(),span)));}
            if mode==4 {entries.clear();}
            file.theme=Some(ThemeDecl{entries,span});
        }
        if mode==3 || mode==4 {
            file.package_designs=vec![source(16,Some("a")),source(29,None),source(18,Some("b"))];
            file.library_packages=vec!["x".into(),"b".into()];
        }
        let input=design_doc::Input::project(Some(&file),file.theme.as_ref());
        let tokens:Vec<_>=file.theme.as_ref().map(inline_design).unwrap_or_default().tokens.into_iter()
            .map(|t|(t.name.line,t.name.value,t.value.value)).collect();
        let sources:Vec<_>=file.package_designs.iter().map(|s|
            (s.source_id,s.package.as_ref().is_some_and(|p|file.library_packages.contains(p)))).collect();
        println!("DESIGN {}",serde_json::json!(["document",input.rows,input.cells,input.ranges,
            input.kinds,input.edges,input.text,file.design.as_ref().map(|s|s.source_id),
            file.theme.is_some(),sources,tokens]));
    }
}
