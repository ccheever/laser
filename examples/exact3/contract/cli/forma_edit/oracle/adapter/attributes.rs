// Borrow the lowerer’s preorder expression tags for the style row query.
fn fe_project(root: &Expr) -> (Vec<u8>, Vec<u32>) {
    let mut text = Vec::new();
    let mut nodes = Vec::new();
    let mut pending = vec![root];
    while let Some(expr) = pending.pop() {
        let start = u32::try_from(text.len()).unwrap();
        let kind = match expr {
            Expr::None(_) => 0,
            Expr::Str(word, _) => {
                text.extend_from_slice(word.as_bytes());
                1
            }
            Expr::Ident(..) => 2,
            Expr::Call(..) => 3,
            Expr::Ternary(_, yes, no, _)
            | Expr::Match {
                some: yes,
                none: no,
                ..
            } => {
                pending.extend([no.as_ref(), yes.as_ref()]);
                4
            }
            Expr::Let { body, .. } => {
                pending.push(body);
                5
            }
            _ => 6,
        };
        nodes.extend([kind, start, u32::try_from(text.len()).unwrap()]);
    }
    (text, nodes)
}

/// Style rows in publication order.
fn fe_styles(a: &Attr) -> Vec<StyleId> {
    let (text, nodes) = fe_project(&a.value);
    let mut bytes = [0; 256];
    let count = crate::fe::cli_fe_styles(a.name.as_bytes(), &text, &nodes, &mut bytes).unwrap();
    bytes[..count as usize]
        .iter()
        .map(|&i| StyleId::ALL[i as usize])
        .collect()
}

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
        for lowered in [fe_styles(a),fe_styles(&Attr{name:row.to_owned(),..a.clone()})]{
            attrs.extend([u32::try_from(ids.len()).unwrap(),lowered.len().try_into().unwrap()]);
            ids.extend(lowered.iter().map(|x|*x as u32));
        }
    }
    let pos=usize::try_from(crate::fe::cli_style_attr(&names,row.as_bytes(),&attrs,&ids).unwrap()).unwrap();
    pos.checked_sub(1).map(|i|&decl.attrs[i])
}
