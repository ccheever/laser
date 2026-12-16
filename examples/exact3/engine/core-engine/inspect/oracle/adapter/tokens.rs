fn inspect_site_tokens(engine:&k::CeEngine,snapshot:Option<&crate::style_snapshot::DevStyleSnapshot>,node:u32)->Vec<(String,String)> {
    let pairs:Vec<_>=snapshot.into_iter().flat_map(|s|s.inspect_pairs())
        .map(|(node,view)|k::CeSnapshotPair{node,view}).collect();
    let mut pool=Vec::new();
    let mut span=|s:&str|{
        let first=pool.len().try_into().unwrap();
        pool.extend_from_slice(s.as_bytes());
        k::CeSpan{first,count:s.len().try_into().unwrap()}
    };
    let tokens:Vec<_>=snapshot.into_iter().flat_map(|s|s.inspect_tokens())
        .map(|(view,name,value)|k::CeInspectToken{view,name:span(name),value:span(value)}).collect();
    let mut order=vec![0;tokens.len()];
    let n=k::ce_inspect_tokens(engine,snapshot.is_some(),node,&pairs,&tokens,&pool,&mut order).unwrap();
    let text=|s:k::CeSpan|std::str::from_utf8(&pool[s.first as usize..(s.first+s.count) as usize]).unwrap().to_owned();
    order[..usize::try_from(n).unwrap()].iter().map(|&i|{
        let row=&tokens[i as usize];
        (text(row.name),text(row.value))
    }).collect()
}
