fn evaluate(op:u32,items:&[Item],mut names:Option<&mut dyn Names>,vocab:Option<&dyn Fn(&str)->bool>)->Result<(u32,Vec<u8>),FoldError>{
    let mut s=Vec::new();
    qitems(&mut s,items);
    let mut replies=vec![];
    let mut levels=vec![];
    let mut frames=[0u32;260];
    let mut pool=vec![0u8;256];
    let mut tmp=vec![0u8;256];
    let mut work=vec![0u64;64];
    let mut dst=vec![0u8;256];
    loop{
        let n=laser_forma::forma_quantity_step(op,&s,&replies,&mut frames,&mut pool,&mut tmp,&mut work,&mut dst).unwrap();
        if n==u32::MAX{
            frames.fill(0);
            pool.resize(pool.len()*2,0);tmp.resize(tmp.len()*2,0);work.resize(work.len()*2,0);dst.resize(dst.len()*2,0);continue
        }
        let tag=u32::from_le_bytes(dst[..4].try_into().unwrap());
        let body=&dst[4..n as usize];
        let key=||std::str::from_utf8(body).unwrap();
        let answer=match tag{
            0=>return Ok((u32::from_le_bytes(body[..4].try_into().unwrap()),body[4..].to_vec())),
            1|2|9 if op==35=>return Ok((tag,vec![])),
            3=>qanswer(&names.as_deref_mut().unwrap().named(key())?),
            4=>(vocab.unwrap()(key()) as u32,vec![]),
            5=>(names.as_deref_mut().unwrap().base(key()) as u32,vec![]),
            11=>{let g=crate::bound::deeper();let ok=g.is_some();levels.push(g);(ok as u32,vec![])},
            13=>{levels.pop().unwrap();(0,vec![])},
            _=>return fail(match tag{
                1=>"forma-kind",2=>"forma-unknown-token",6=>"forma-syntax",8=>"forma-length-size",
                9=>"forma-var",10=>"forma-value-depth",12=>"forma-reference-depth",_=>unreachable!()
            },key())
        };
        qreply(&mut replies,answer);
    }
}
pub(crate) fn inferred(items:&[Item],named:&dyn Fn(&str)->bool)->Option<Kind>{
    match evaluate(35,items,None,Some(named)).unwrap().0{
        1=>Some(Kind::Length),2=>Some(Kind::Number),9=>None,_=>unreachable!()
    }
}
pub(crate) fn length(items:&[Item],names:&mut dyn Names,named:&dyn Fn(&str)->bool)->Result<Length,FoldError>{
    let (tag,bytes)=evaluate(36,items,Some(names),Some(named))?;
    let n=||f64::from_le_bytes(bytes[..8].try_into().unwrap());
    Ok(match tag{
        2=>Length::Px(n()),3=>Length::Rem(n()),4=>Length::Em(n()),
        5=>Length::Named(String::from_utf8(bytes).unwrap()),
        6=>crate::residual::forma_unpack(&bytes),_=>unreachable!()
    })
}
pub(crate) fn number(items:&[Item],names:&mut dyn Names)->Result<f64,FoldError>{
    let (_,bytes)=evaluate(37,items,Some(names),None)?;
    Ok(f64::from_le_bytes(bytes.try_into().unwrap()))
}
