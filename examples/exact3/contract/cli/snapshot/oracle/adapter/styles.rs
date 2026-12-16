fn snapshot_classes(file:&File)->(Vec<u8>,Vec<u32>,Vec<u8>,Vec<contract_syntax::Span>){
    let (mut text,mut ends,mut tags,mut spans)=(Vec::new(),Vec::new(),Vec::new(),Vec::new());
    let mut push=|s:&str|{
        text.extend(s.as_bytes());
        ends.push(u32::try_from(text.len()).unwrap());
    };
    for s in &file.styles {push(&s.name);}
    fn id(e:&Expr)->Option<&str>{if let Expr::Ident(s,_)=e{Some(s)}else{None}}
    for c in &file.components {
        Node::walk(&c.view).for_each(|node|{
            if let Node::Element{attrs,..}=node{
                for attr in attrs{
                    let (tag,a,b)=match &attr.value{
                        Expr::Ternary(_,a,b,_)=>(4,id(a),id(b)),
                        e=>(0,id(e),None),
                    };
                    push(&attr.name);
                    push(a.unwrap_or(""));
                    push(b.unwrap_or(""));
                    tags.push(tag+u8::from(a.is_some())+2*u8::from(b.is_some()));
                    spans.push(attr.span);
                }
            }
        });
    }
    (text,ends,tags,spans)
}
