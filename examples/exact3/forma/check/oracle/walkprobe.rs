    let tuples=c.axes().unwrap();
    c.dials();c.declare();assert!(c.kinds().is_none());
    c.traced=traced;c.errors.clear();
    let mut out=vec![];
    fn u(d:&mut Vec<u8>,v:u32){d.extend(v.to_le_bytes())}
    for (i,t) in design.tokens.iter().enumerate(){
        if op==10{
            u(&mut out,c.alias(i,&t.value.value).map_or(0,|j|j as u32+1));
        }else if op==11{
            let kind=c.kinds[i];
            u(&mut out,match c.inherited_value(0,&t.value,kind){
                None=>kind as u32,Some(None)=>10,Some(Some(Value::Inherited(k)))=>{assert_eq!(k,kind);9}
                _=>unreachable!()
            });
        }else{
            for j in 0..tuples{
                let result=c.value(i,j);
                match result{
                    Some(Value::Number(n))=>{u(&mut out,1);out.extend(n.to_le_bytes())}
                    None=>u(&mut out,0),
                    _=>unreachable!()
                }
            }
            c.unselected(i);
            for which in std::iter::once(None).chain((0..t.whens.len()).map(Some)){
                u(&mut out,c.selected[i].contains(&which) as u32)
            }
            graph_packet(&c,i,tuples,&mut out)
        }
    }
    (out,c.errors)
}
