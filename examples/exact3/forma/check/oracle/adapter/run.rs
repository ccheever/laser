fn refusal(tab:&[u32],n:u32,errors:&[u8])->CheckResult{
    let mut work=vec![0;errors.len()/8];
    let mut dst=vec![0;errors.len()];
    let len=k::forma_finish(errors,&mut work,&mut dst).unwrap() as usize;
    let mut r=View(&dst[..len]);let mut out=vec![];
    while !r.0.is_empty(){out.push(r.diagnostic())}
    Err((out,(0..n).map(|i|kind(tab[(tab[2]+12*i) as usize])).collect()))
}
pub(crate) fn check(design:&Design,vocab:&Vocab)->CheckResult{
    let data=packet(design,vocab);
    let s=data.as_slice();
    let n=design.tokens.len() as u32;let d=design.dials.len() as u32;
    let mut digits=vec![0;2048];
    let mut err=vec![];
    let tuples=report(&mut err,|b|{
        let r=k::forma_axes(s,&mut digits,b).unwrap();
        if r as u32==u32::MAX{grow(&mut digits)}
        r
    });
    let mut tab=vec![0;128];
    let mut dials=vec![];
    let replies=design.dials.iter().enumerate().map(|(i,d)|literal(s,d,i as u32)).collect::<Vec<_>>();
    while k::forma_check_registry(s,&mut tab).unwrap()==u32::MAX{grow(&mut tab)}
    let mut size=512;
    let mut diag=vec![];
    'declarations:loop{
        diag.resize(size,0);
        k::forma_check_registry(s,&mut tab).unwrap();
        let mut p=0;
        for (i,(x,_)) in replies.iter().enumerate(){
            p=k::forma_check_dial(s,x,i as u32,&mut tab,&mut diag,p).unwrap();
            if p==u32::MAX{size*=2;continue 'declarations}
        }
        let extra=k::forma_declare(s,&mut tab,&mut diag[p as usize..]).unwrap();
        if extra==u32::MAX{size*=2;continue}
        err.extend_from_slice(&diag[..(p+extra) as usize]);break
    }
    for (i,(_,color)) in replies.into_iter().enumerate(){
        let p=tab[1] as usize+i*10;
        dials.push(read_dial(tab[p],f64::from_bits(tab[p+1] as u64|((tab[p+2] as u64)<<32)),color))
    }
    let tape=buffer(|dst|k::forma_kind_input(s,&mut tab,dst).unwrap());
    let mut scratch=tab.clone();
    let deep=report(&mut err,|b|{
        scratch.copy_from_slice(&tab);
        k::forma_check_kinds(s,&tape,&mut scratch,b).unwrap()
    });
    let tab=scratch.as_slice();
    if !k::forma_ready(tuples,deep).unwrap(){return refusal(tab,n,&err)}
    let traced=crate::trace::on() as u32;
    let size=k::forma_graph_start(n,d,tuples,traced,&mut []).unwrap();
    let mut g=vec![0;size as usize+64];
    k::forma_graph_start(n,d,tuples,traced,&mut g).unwrap();
    let mut h=Loans{s,tab,digits:&digits,vocab,g,values:vec![None,None],dials,err};
    let mut out=vec![];let mut values=vec![];let mut req=[0;3];
    loop{
        let errors=h.err.len() as u32;
        report(&mut h.err,|b|k::forma_schedule(s,tab,errors,&mut h.g,&mut req,b).unwrap() as u64);
        let [op,i,j]=req;
        match op{
            0=>break,
            1=>{let v=h.value(i,j);values.extend(h.values[v as usize].clone())}
            2=>h.hidden(i,j),
            3=>out.push((i,h.metadata(i,std::mem::take(&mut values)))),
            4=>h.sweep(),
            _=>unreachable!(),
        }
    }
    report(&mut h.err,|b|k::forma_exports(s,tab,b).unwrap() as u64);
    if !k::forma_accepted(s,tab,h.err.len() as u32).unwrap(){return refusal(tab,n,&h.err)}
    let tokens=out.into_iter().map(|(i,mut token)|{h.read_graph(i,&mut token,design);token}).collect();
    Ok((tokens,tuples as usize,h.dials.into_iter().map(Option::unwrap).collect()))
}
