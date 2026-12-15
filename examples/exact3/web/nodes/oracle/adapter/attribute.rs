    use crate::webnodes_k::ffi;
    let (ty,bits,text)=match value {
        PropValue::Str(s)=>(0,0,s.as_str()),
        PropValue::Bool(v)=>(1,u64::from(*v),""),
        PropValue::Int(n)=>(2,*n as u64,""),
        PropValue::Float(n)=>(3,n.to_bits(),""),
    };
    let mut names=Vec::new();
    let mut ends=Vec::new();
    for name in ids {
        names.extend_from_slice(name.as_bytes());
        ends.push(u32::try_from(names.len()).unwrap());
    }
    let ns=u32::from(namespace==super::nodes::SVG);
    let key=text.trim_start_matches('/').split(['?','#']).next().unwrap();
    let published=plan.and_then(|p|p.facts.asset_urls.get(key)).map(|s|s.as_bytes()).unwrap_or(&[]);
    let mut buf=vec![0;6*(text.len()+published.len())+512];
    let n=ffi::web_nodes_scalar(id as u32,ns,ty,bits,tag.as_bytes(),text.as_bytes(),&names,&ends,published,&mut buf).unwrap();
    crate::nodes_adapter::detail("scalar");
    if n==-3 {
        let why=crate::nodes_adapter::bytes(512+6*(text.len()+tag.len()),|b|
            ffi::web_nodes_scalar_error(id as u32,ns,ty,bits,tag.as_bytes(),text.as_bytes(),&names,&ends,b));
        assert!(!why.is_empty());
        return Err(why);
    }
    buf.truncate(usize::try_from(n).unwrap());
    Ok(String::from_utf8(buf).unwrap())
}

