fn at_origin_facts(opened:&CollectionPlan)->u32 {
    let d=opened.declaration();
    [d.has_mapped_fields(),d.has_composite_key(),d.is_in_served_order(),d.has_projected_order(),
     opened.paging().is_some(),notebook_write_stamps(opened),d.served.is_some()]
        .into_iter().enumerate().map(|(i,b)|u32::from(b)<<i).sum()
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
