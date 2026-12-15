    c.axes(); c.dials(); c.declare();assert!(c.kinds().is_none());
    assert!(c.errors.is_empty(),"{:?}",c.errors);
    let mut out=vec![];
    for (i,t) in design.tokens.iter().enumerate(){
        let fixed=c.scheme(t,&values[i]);
        let pairs=c.pairs(i,t);
        out.extend((fixed as u32).to_le_bytes());
        let mut list=vec![];
        for p in pairs {list.extend((p.len() as u32).to_le_bytes());list.extend(p.as_bytes())}
        out.extend((list.len() as u32).to_le_bytes());out.extend(list);
    }
    (out,c.errors)
}
