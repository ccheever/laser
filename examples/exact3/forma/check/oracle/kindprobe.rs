    c.axes();c.dials();c.declare();
    let mut out=vec![];
    let deep=c.kinds();
    if let Some(i)=deep{
        let (id,msg)=crate::bound::too_deep();c.at(&design.tokens[i].name,id,msg)
    }
    out.extend(deep.map_or(0,|i|i as u32+1).to_le_bytes());
    for (k,b) in c.kinds.iter().zip(&c.refused){
        out.push(*k as u8);out.push(*b as u8);
    }
    (out,c.errors)
}
