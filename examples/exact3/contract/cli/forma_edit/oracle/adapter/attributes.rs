fn attr_at(file:&contract_syntax::File,line:u32,col:u32)->Option<&Attr>{
    let mut attrs:Vec<_>=file.styles.iter().flat_map(|s|&s.attrs).collect();
    for c in &file.components {
        for node in Node::walk(&c.view){
            if let Node::Element{attrs:written,..}=node {attrs.extend(written);}
        }
    }
    let spans:Vec<_>=attrs.iter().flat_map(|a|[u32::from(a.written),a.span.line,a.span.col]).collect();
    let pos=usize::try_from(crate::fe::cli_attr_at(&spans,line,col).unwrap()).unwrap();
    pos.checked_sub(1).map(|i|attrs[i])
}
fn plain(e:&Expr)->bool{
    fn tag(e:&Expr)->u32 {
        match e{Expr::Number(..)=>1,Expr::Str(..)=>2,Expr::Unary(UnOp::Neg,..)=>3,_=>0}
    }
    let child=match e{Expr::Unary(_,inner,_)=>tag(inner),_=>0};
    crate::fe::cli_plain(tag(e),child).unwrap()
}
fn style_attribute<'a>(decl:&'a contract_syntax::StyleDecl,row:&str)->Option<&'a Attr>{
    let (mut names,mut attrs,mut ids)=(Vec::new(),Vec::new(),Vec::new());
    for a in &decl.attrs{
        attrs.extend([u32::from(a.written),names.len().try_into().unwrap(),a.name.len().try_into().unwrap()]);
        names.extend(a.name.bytes());
        for lowered in [contract_lower::tags::rows(a),contract_lower::tags::rows(&Attr{name:row.to_owned(),..a.clone()})]{
            attrs.extend([u32::try_from(ids.len()).unwrap(),lowered.len().try_into().unwrap()]);
            ids.extend(lowered.iter().map(|x|*x as u32));
        }
    }
    let pos=usize::try_from(crate::fe::cli_style_attr(&names,row.as_bytes(),&attrs,&ids).unwrap()).unwrap();
    pos.checked_sub(1).map(|i|&decl.attrs[i])
}
