    c.axes();c.dials();c.declare();assert!(c.kinds().is_none());
    c.traced=traced;c.errors.clear();
    let mut x=vec![];let mut out=vec![];
    fn u(d:&mut Vec<u8>,v:u32){d.extend(v.to_le_bytes())}
    fn string(d:&mut Vec<u8>,s:&str){u(d,s.len() as u32);d.extend(s.as_bytes())}
    u(&mut x,traced as u32);
    for &(tuple,mode,key) in events{
        u(&mut x,tuple);u(&mut x,mode);string(&mut x,key);
        if tuple<4{
            c.stack.push(0);c.at.push((traced && tuple!=3).then_some(tuple as usize));
        }
        let mut scope=Scope{checker:&mut c,tuple:(tuple%3) as usize};
        let result=match mode{
            0=>scope.named(key).map(|v|match v{
                Named::Role(s)=>{u(&mut out,4);string(&mut out,&s)}
                Named::Unknown=>u(&mut out,0),
                _=>u(&mut out,1),
            }),
            1=>{u(&mut out,if scope.base(key){3}else{0});Ok(())}
            2=>match scope.declared(key){None=>{u(&mut out,0);Ok(())},Some(v)=>v.map(|_|u(&mut out,1))},
            3=>{c.note_bases(&Value::Length(Length::Named(key.to_owned())));u(&mut out,0);Ok(())},
            4=>{u(&mut out,if (c.named_length)(key){3}else{0});Ok(())}
            _=>unreachable!(),
        };
        if let Err(e)=result{u(&mut out,5);string(&mut out,e.id);string(&mut out,&e.message)}
        if tuple<4{c.stack.pop();c.at.pop();}
    }
    graph_packet(&c,0,3,&mut out);
    (x,out)
}
fn graph_packet(c:&Checker<'_>,i:usize,tuples:usize,out:&mut Vec<u8>){
    fn u(out:&mut Vec<u8>,v:u32){out.extend(v.to_le_bytes())}
    fn list(out:&mut Vec<u8>,v:impl IntoIterator<Item=u32>){
        let items=v.into_iter().collect::<Vec<_>>();
        u(out,items.len() as u32);
        for n in items{u(out,n)}
    }
    let base=|s:&String|c.bases.iter().position(|b|b==s).unwrap() as u32;
    list(out,c.refs[i].iter().map(|&j|j as u32));
    list(out,c.reads[i].iter().map(|&j|j as u32));
    list(out,c.based[i].iter().map(base));
    list(out,c.used[i].iter().map(|&j|j as u32));
    if !c.traced{u(out,0);return}
    u(out,tuples as u32);
    for t in 0..tuples{
        for w in c.selected_by_tuple.get(&(i,t)).unwrap_or(&[None,None]){
            u(out,w.map_or(0,|k|k as u32+1));
        }
    }
    if c.refs[i].is_empty() && c.based[i].is_empty(){u(out,0);return}
    let mut distinct=vec![];let mut ids=vec![];
    for t in 0..tuples{
        let read=c.tuple_refs.get(&(i,t)).cloned().unwrap_or_default();
        let idx=distinct.iter().position(|r|*r==read).unwrap_or_else(||{distinct.push(read);distinct.len()-1});
        ids.push(idx as u8)
    }
    u(out,distinct.len() as u32);
    for (refs,bases) in distinct{
        list(out,refs);list(out,bases.iter().map(base))
    }
    out.extend(ids)
}
