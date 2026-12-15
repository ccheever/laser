fn at_origin_facts(opened:&CollectionPlan)->u32 {
    let plan=opened.plan();
    let d=opened.declaration();
    let r=d.served.as_ref();
    let operations:Vec<_>=d.sites.iter().map(|site|site.operation as u8).collect();
    let columns=[d.key.0,d.authority as u32,u32::from(r.is_some()),r.map_or(0,|s|s.source.0),
                 r.and_then(|s|s.second_key).map_or(u32::MAX,|v|v.0),
                 r.map_or(0,|s|s.field_pointers.len() as u32),u32::from(opened.paging().is_some())];
    let t=at_views::bytecode::Tables::new(plan);
    let answer=crate::at_bridge::at_selection_origin_facts(&t.p,&t.text,plan.app_id.as_bytes(),
                 d.name.as_bytes(),&d.order,&operations,&columns).unwrap();
    assert!(answer<128);
    answer
}

fn at_origin_recipe(mode:OriginCollection)->(&'static str,&'static [&'static str]) {
    let calls=["exact_origin_links_create_flat","exact_origin_links_create_projected",
               "exact_origin_links_create_notebook"];
    let sets:[&'static [&'static str];4]=[&[],&[],&["--features","projected-order"],&["--features","notebook-write-stamps"]];
    let bits=crate::at_bridge::at_selection_origin_recipe(mode as u32).unwrap();
    (calls[(bits&255) as usize],sets[((bits>>8)&255) as usize])
}

fn at_origin_suffix(entries:ClockEntries)->(String,String) {
    let mut pair=Vec::new();
    loop {
        let n=crate::at_bridge::at_selection_origin_suffix(entries.wall,entries.elapsed,&mut pair).unwrap();
        if n<0 {pair.resize((-n).try_into().unwrap(),0);continue}
        let at=4+u32::from_le_bytes(pair[..4].try_into().unwrap()) as usize;
        return (std::str::from_utf8(&pair[4..at]).unwrap().to_owned(),
                std::str::from_utf8(&pair[at..n as usize]).unwrap().to_owned())
    }
}
