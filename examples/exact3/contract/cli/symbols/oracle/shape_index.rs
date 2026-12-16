fn shape_index(trials:u32){
    let mut checked=0;
    let mut seed=0x57613918u32;
    let words=["","abc","a","b","x","x","xa","é","x\0","雪","🪐","aa"];
    for i in 0..trials {
        let mut keys=Vec::new();
        let mut table=std::collections::BTreeMap::new();
        for n in 0..i%9{
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let id=match (seed>>16)%4 {0=>None,1=>Some(0),2=>Some(1),_=>Some(0xfffffffe)};
            let k=(id,words[(seed as usize>>8)%words.len()]);
            keys.push(k);
            table.insert(k,n);
        }
        let query=if i%5==0 {Some((None,"x".to_owned()))}
            else if i%5==1 {keys.last().map(|(id,n)|(*id,n.to_string()))} else {None};
        let answer=match &query{
            Some((id,n))=>if table.contains_key(&(*id,n.as_str())){"1".into()}else{"0".into()},
            None=>table.values().map(u32::to_string).collect::<Vec<_>>().join(",")
        };
        let p=shape_packet(query.as_ref(),keys.into_iter()).finish();
        compare(cli_k::cli_symbol_shape_index,&p,answer.as_bytes());
        if i<60 {println!("{}",serde_json::json!(["symbol_shape_index",p,answer]));}
        checked+=1;
    }
    eprintln!("symbol_shape_index {checked}");
}
