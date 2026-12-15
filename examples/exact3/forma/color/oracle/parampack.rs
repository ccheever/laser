fn param_packet(p:&crate::params::Params, design:Option<&Design>)->Vec<u8>{
    fn put(d:&mut Vec<u8>,i:usize,n:u32){d[i..i+4].copy_from_slice(&n.to_le_bytes())}
    fn add(d:&mut Vec<u8>,i:usize,text:&str){
        put(d,i,u32::try_from(d.len()).unwrap());
        d.extend(u32::try_from(text.len()).unwrap().to_le_bytes());
        d.extend(text.as_bytes());
    }
    let counts=[p.list.len(),p.components.len(),p.joined.len(),p.joined_icons.len(),
        design.map_or(0,|d|d.tokens.len()), design.map_or(0,|d|d.icons.len()),
        design.map_or(0,|d|d.components.iter().map(|c|c.params.len()).sum()),
        design.map_or(0,|d|d.params.len())];
    let header=32+20*counts[0]+4*counts[1..6].iter().sum::<usize>()+32*counts[6]+24*counts[7];
    let mut d=vec![0;header];
    for (i,n) in counts.iter().enumerate(){put(&mut d,4*i,(*n).try_into().unwrap())}
    let mut i=32;
    for q in &p.list {
        for s in [&q.token,&q.full,&q.kind,&q.default] {add(&mut d,i,s);i+=4}
        put(&mut d,i,q.from_design as u32);i+=4;
    }
    for s in &p.components {add(&mut d,i,s);i+=4}
    for t in p.joined.iter().chain(&p.joined_icons){add(&mut d,i,&t.name.value);i+=4}
    if let Some(x)=design{
        for t in x.tokens.iter().chain(&x.icons){add(&mut d,i,&t.name.value);i+=4}
        for c in &x.components {
            for q in &c.params {
                for s in [&c.name.value,&q.name.value,&q.kind,&q.value.value]{add(&mut d,i,s);i+=4}
                for n in [q.name.line,q.name.col,q.value.line,q.value.col]{put(&mut d,i,n);i+=4}
            }
        }
        for t in &x.params {
            for s in [&t.name.value,&t.value.value]{add(&mut d,i,s);i+=4}
            for n in [t.name.line,t.name.col,t.value.line,t.value.col]{put(&mut d,i,n);i+=4}
        }
    }
    assert_eq!(i,header);
    d
}
