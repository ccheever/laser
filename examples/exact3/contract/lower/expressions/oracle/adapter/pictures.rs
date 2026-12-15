fn share_pictures(view:&[Node],args:&[Expr])->Result<(),LowerError>{
    let mut text=vec![];
    let mut put=|s:&str| {
        let off=u32::try_from(text.len()).unwrap();
        text.extend(s.as_bytes());
        [off,u32::try_from(s.len()).unwrap()]
    };
    let mut files=vec![];
    let mut literals=vec![];
    for arg in args {
        if let Expr::NamedArg(key,v,_)=arg {
            if let Expr::List(items,_)=v.as_ref() {
                let range=put(key);
                for x in items {
                    if let Expr::Str(s,span)=x {
                        files.extend(range);files.extend(put(s));
                        literals.push((s,*span));
                    }
                }
            }
        }
    }
    let mut nodes=vec![];
    let mut fields=vec![];
    for node in Node::walk(view) {
        match node {
            Node::Element{tag,attrs,..}=>{
                nodes.extend(put(tag));
                nodes.extend([u32::try_from(fields.len()/4).unwrap(),u32::try_from(attrs.len()).unwrap()]);
                for a in attrs {
                    fields.extend(put(&a.name));
                    fields.extend(if let Expr::Str(s,_)=&a.value {put(s)} else {[u32::MAX,0]});
                }
            }
            Node::Use{..}|Node::Children{..}=>nodes.extend([u32::MAX,0,0,0]),
            _=>{}
        }
    }
    let mut slots=vec![0;nodes.len()+2];
    let result=cl_ffi::cl_expressions_share_pictures(&text,&nodes,&fields,&files,&mut slots).unwrap();
    if result==0 {return Ok(())}
    let (s,at)=literals[result as usize-1];
    let id=&s[1..];
    crate::err("lower-share-picture",format!("`files=[\"#{id}\"]` names no element: nothing in the view has `id=\"{id}\"`, so there is no element to draw. Give the element to share `id=\"{id}\"`"),at)
}
