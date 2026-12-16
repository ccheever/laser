pub(crate) fn directory(names:&[&str],queries:&[&str],last:bool)->Vec<usize>{
    let pack=|rows:&[&str]|{
        let mut out=vec![];
        for v in rows{out.extend((u32::try_from(v.len()).unwrap()).to_le_bytes());out.extend(v.as_bytes())}
        out
    };
    let mut table=vec![0;3*(2*names.len()+1)];
    let mut ids=vec![0;queries.len()];
    let n=k::forma_export_directory(&pack(names),&pack(queries),last,&mut table,&mut ids).unwrap();
    assert_eq!(n as usize,queries.len());
    ids.into_iter().map(|i|i as usize).collect()
}
pub(crate) fn winners<'a>(all:&'a [(String,serde_json::Value)],last:bool)->HashMap<&'a str,&'a serde_json::Value>{
    let names=all.iter().map(|(n,_)|n.as_str()).collect::<Vec<_>>();
    directory(&names,&names,last).into_iter().enumerate().filter(|(i,id)|i+1==*id).map(|(i,_)|(names[i],&all[i].1)).collect()
}
pub(crate) fn last_by_name(tokens:&crate::export::ByContext)->Lasts<'_>{
    tokens.iter().map(|(c,all)|(c.as_str(),winners(all,true))).collect()
}
fn impacts(cur:&Folding,current:&str,changes:&mut [DialChange],vocab:&Vocab){
    for change in changes{
        let set=Op::SetDial{name:change.dial.clone(),value:change.value.clone()};
        let Some(after)=crate::apply_all(current,&[set],vocab).ok().and_then(|e|crate::check(&e.text,vocab).ok()) else{continue};
        let ids=directory(&after.tokens.iter().map(|t|t.name.as_str()).collect::<Vec<_>>(),&cur.tokens.iter().map(|t|t.name.as_str()).collect::<Vec<_>>(),false);
        let mut equal=vec![];
        for (t,&id) in cur.tokens.iter().zip(&ids){
            let moved=id.checked_sub(1).map_or(&[][..],|n|after.tokens[n].values.as_slice());
            equal.extend((u32::try_from(t.values.len().min(moved.len())).unwrap()).to_le_bytes());
            equal.extend(t.values.iter().zip(moved).map(|(a,b)|equality::value(a,b) as u8));
        }
        let out=receive(|dst|k::forma_export_impacts(&equal,dst).unwrap());
        let mut r=View(&out);
        while !r.0.is_empty(){
            let i=r.word() as usize;
            let j=r.word() as usize;
            change.impact.push(Impact{token:cur.tokens[i].name.clone(),tuple:label(cur,j),before:cur.tokens[i].values[j].css(),after:after.tokens[ids[i]-1].values[j].css()})
        }
    }
}
impl Dialed{
    fn fall(&mut self,token:String,literal:Fallback,why:String){
        let (tag,block,msg,ops)=match literal{
            Fallback::Literal(Ok(ops))=>(0,String::new(),String::new(),ops),
            Fallback::Literal(Err((b,w)))=>(1,b,w,vec![]),
            Fallback::Report(b,w)=>(2,b,w,vec![])
        };
        let out=receive(|dst|k::forma_export_fallback(tag,why.as_bytes(),msg.as_bytes(),dst).unwrap());
        let mut r=View(&out);
        let action=r.word();
        let text=String::from_utf8(r.0.to_owned()).unwrap();
        match action{
            1=>self.fallback.push((token,ops)),2=>self.refused.push((token,block,text)),3=>self.reported.push((token,block,text)),_=>unreachable!()
        }
    }
}
