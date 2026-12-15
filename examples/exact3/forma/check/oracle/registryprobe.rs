    fn u(d:&mut Vec<u8>,v:u32){d.extend(v.to_le_bytes())}
    fn string(d:&mut Vec<u8>,s:&str){u(d,s.len() as u32);d.extend(s.as_bytes())}
    c.axes();
    let mut x=vec![];let mut out=vec![];
    for d in &design.dials{
        let mut answer=vec![];
        if d.kind==DialKind::Color {
            let literal=css::parse(&d.value.value)
                .map_err(|message|FoldError{id:css::refusal_id(&d.value.value,&message),message})
                .and_then(|items|fold::color(&items,&mut Literal{roles:&c.roles}));
            match literal{
                Ok(f@Folded::Host(_))=>{u(&mut answer,1);answer.extend(f.css().as_bytes())}
                Ok(_)=>u(&mut answer,0),
                Err(e)=>{u(&mut answer,2);string(&mut answer,e.id);string(&mut answer,&e.message)}
            }
        }
        u(&mut x,answer.len() as u32);x.extend(answer)
    }
    CHECK_REQUESTS.take();
    c.dials();c.declare();
    let requests=CHECK_REQUESTS.take();
    for (i,d) in design.dials.iter().enumerate(){
        u(&mut out,requests.contains(&i) as u32);
        let (kind,bits)=match c.dials.get(&*d.name.value).map(|(_,v)|v){
            None=>(0,0),Some(DialValue::Color(_))=>(1,0),
            Some(DialValue::Inherited(k))=>(4+*k as u32,0),
            Some(DialValue::Length(v))=>(2,v.to_bits()),
            Some(DialValue::Number(v))=>(3,v.to_bits())
        };
        u(&mut out,kind);out.extend(bits.to_le_bytes())
    }
    u(&mut out,c.inherited as u32);
    for &refused in &c.refused{u(&mut out,refused as u32)}
    for &key in keys {
        string(&mut x,key);
        u(&mut out,c.names.get(key).map_or(0,|i|*i as u32+1));
        u(&mut out,c.dials.get(key).map_or(0,|(i,_)|*i as u32+1));
        u(&mut out,c.refused_names.contains(key) as u32);
        u(&mut out,c.icons.contains(key) as u32);
        string(&mut out,&c.role_key(key).map(|(_,row)|row).unwrap_or_default());
        let mut literal=Literal{roles:&c.roles};
        match literal.named(key){
            Ok(Named::Unknown)=>u(&mut out,0),
            Ok(Named::Role(name))=>{u(&mut out,1);string(&mut out,&name)}
            Err(e)=>{u(&mut out,2);string(&mut out,&e.message)}
            _=>unreachable!(),
        }
    }
    (x,out,c.errors)
}
