    let Node::Record(_,_,_,members)=desc.node(node) else {return};
    let mut names=vec![];
    let mut ends=vec![];
    let (shape,values):(u32,Vec<&Value>)=match written.map(|v|&v.v){
        Some(V::Tuple(items))=>(16,items.iter().collect()),
        Some(V::Record(fields))=>(18,fields.iter().map(|(key,v)|{
            names.extend_from_slice(key.text.as_bytes());
            ends.push(u32::try_from(names.len()).unwrap());
            v
        }).collect()),
        _=>(0,vec![])
    };
    for (i,m) in members.iter().enumerate() {
        let selected=st_k::st_member(shape,i.try_into().unwrap(),values.len().try_into().unwrap(),&names,&ends,m.name.as_bytes()).unwrap();
        let raw=values.get(selected as usize).map(|v|&text[v.span.0..v.span.1]);
        let default=default_text(desc,m);
        visit(m,raw.or(default.as_deref()),raw);
    }
}
