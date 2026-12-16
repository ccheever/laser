fn history_rows(a:&[(Key,Lit)],b:&[(Key,Lit)])->(Vec<u8>,Vec<u32>){
    history_pack(a.iter().chain(b).map(|(key,value)|(key,value,false)))
}
fn history_pack<'a>(items:impl Iterator<Item=(&'a Key,&'a Lit,bool)>)->(Vec<u8>,Vec<u32>){
    let mut data=Vec::new();
    let mut rows=Vec::new();
    fn append(data:&mut Vec<u8>,rows:&mut Vec<u32>,s:&str) {
        rows.extend([u32::try_from(data.len()).unwrap(),s.len().try_into().unwrap()]);
        data.extend(s.as_bytes());
    }
    for ((style,state,row),value,multi) in items{
        for s in [style,state,row]{append(&mut data,&mut rows,s)}
        let (tag,bytes)=match value{
            Lit::Str(x)=>(0,x.clone()),Lit::Num(n)=>(1,n.to_string()),
            Lit::Bool(x)=>(2,x.to_string()),Lit::Ident(x)=>(3,x.clone()),Lit::Other(x)=>(4,x.clone())
        };
        rows.push(tag+8*u32::from(multi));
        append(&mut data,&mut rows,&bytes);
    }
    (data,rows)
}
