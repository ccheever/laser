fn preview_input(file: &File) -> (Vec<u8>,Vec<u8>) {
    use contract_syntax::Node;
    let mut rows=Vec::new();
    let mut text=Vec::new();
    let mut row=|tag:u32,key:&str,bits:u64,s:Option<&str>| {
        let start=u32::try_from(text.len()).unwrap();
        text.extend_from_slice(key.as_bytes());
        let (lo,hi)=if let Some(value)=s {
            let at=u32::try_from(text.len()).unwrap();
            text.extend_from_slice(value.as_bytes());
            (at,u32::try_from(value.len()).unwrap())
        } else {(bits as u32,(bits>>32) as u32)};
        for word in [tag,start,u32::try_from(key.len()).unwrap(),lo,hi,0] {
            rows.extend_from_slice(&word.to_le_bytes());
        }
    };
    for p in file.previews() {
        row(0,&p.name,p.span.line as u64,None);
        for o in &p.options {
            match &o.value {
                Expr::Str(s,_)=>row(3,&o.name,0,Some(s)),
                Expr::Number(n,_)=>row(4,&o.name,n.to_bits(),None),
                Expr::Bool(b,_)=>row(5,&o.name,*b as u64,None),
                other=>row(6,&o.name,0,Some(&format!("{other:?}"))),
            }
        }
        for node in Node::walk(&p.body) {
            match node {
                Node::Use{name,..}=>row(1,name,0,None),
                _=>row(2,"",0,None),
            }
        }
    }
    (rows,text)
}
