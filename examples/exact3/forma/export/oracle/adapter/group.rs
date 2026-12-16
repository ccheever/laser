pub(crate) fn dials(cur:&Folding,current:&str,candidates:Vec<Candidate>,literal:&mut dyn FnMut(&str)->Fallback,vocab:&Vocab)->Dialed{
    let mut out=Dialed{ops:vec![],changes:vec![],kept:0,refused:vec![],fallback:vec![],reported:vec![]};
    let raw=packet::groups(cur,&candidates.iter().map(|c|(c.dial.as_str(),c.token.as_str(),c.value.as_str())).collect::<Vec<_>>());
    let mut seen=vec![0;candidates.len()];
    let mut held=vec![0;candidates.len()+2];
    while crate::budget::spent().is_none(){
        let data=receive(|dst|k::forma_export_dials(&raw,&mut seen,dst).unwrap());
        let mut v=View(&data);
        let mut status=v.word();
        if status==0{break}
        let ids:Vec<_>=(0..v.word()).map(|_|v.word() as usize).collect();
        let c=&candidates[ids[0]];
        let op=Op::SetDial{name:c.dial.clone(),value:c.value.clone()};
        let mut why=String::from_utf8(v.0.to_owned()).unwrap();
        if status==1{
            let result=crate::apply_all(current,std::slice::from_ref(&op),vocab);
            let same=result.as_ref().is_ok_and(|e|crate::check(&e.text,vocab).is_ok_and(|f|equality::checked(&f.tokens,&cur.tokens)));
            let first=result.as_ref().err().and_then(|ds|ds.first()).map_or(String::new(),|d|format!("{}: {}",d.id,d.message));
            let b=receive(|dst|k::forma_export_movement(false,result.is_ok(),same,c.dial.as_bytes(),c.value.as_bytes(),first.as_bytes(),dst).unwrap());
            let mut v=View(&b);
            status=v.word();
            why=String::from_utf8(v.0.to_owned()).unwrap()
        }
        let members=ids.iter().map(|&i|u32::try_from(i).unwrap()).collect::<Vec<_>>();
        assert_eq!(k::forma_export_dial_reply(status,false,&members,&mut held).unwrap(),0);
        match status{
            1=>{
                out.ops.push(op);
                out.changes.push(DialChange{dial:c.dial.clone(),value:c.value.clone(),from:ids.iter().map(|&i|candidates[i].token.clone()).collect(),impact:vec![]});
            }
            2=>{},
            3=>for i in ids{let t=&candidates[i].token;out.fall(t.clone(),literal(t),why.clone())}
            _=>unreachable!()
        }
    }
    if !out.ops.is_empty() && crate::budget::spent().is_none(){
        let accepted=crate::apply_all(current,&out.ops,vocab).is_ok();
        let b=receive(|dst|k::forma_export_movement(true,accepted,false,&[],&[],&[],dst).unwrap());
        let mut v=View(&b);
        let n=k::forma_export_dial_reply(v.word(),true,&[],&mut held).unwrap();
        if n!=0{
            out.changes.clear();out.ops.clear();
            for &id in &held[2..2+n as usize]{
                let i=id as usize;
                let t=&candidates[i].token;
                out.fall(t.clone(),literal(t),String::from_utf8(v.0.to_vec()).unwrap())
            }
        }
    }
    out.kept=held[1] as usize;
    out
}
