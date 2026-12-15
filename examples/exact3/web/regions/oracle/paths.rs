include!("abi/regions.rs");

fn main() {
    let parts=["", "/", "/regions", "regions", "//", "/regions/", "regions2",
        "-_", "_", "Z9", "12", "a", ":", ":id", "π", "🪶", ".", "?", "#",
        "\n", "\r", "\t", "\0", "a/b", "z-", "r_"];
    let mut seed=0xc01dcafeu32;
    let mut next=||{
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed>>8) as usize
    };
    let mut cases=0;
    for i in 0..1_000_000u32 {
        let mut name=String::new();
        let mut path=String::new();
        if i&1!=0 {path.push('/');}
        for _ in 0..next()%5 {name.push_str(parts[next()%parts.len()]);}
        for _ in 0..next()%9 {path.push_str(parts[next()%parts.len()]);}
        if i%3==0 {name=format!("_item{i}");}
        if i%997==0 {path.push_str(&"x".repeat(4096));}
        let missing=i&2!=0;
        let admitted=web_regions_literal_route(name.as_bytes(),path.as_bytes(),missing).unwrap();
        assert_eq!(admitted,route(&name,&path,missing),"case {i}, name {name:?}, path {path:?}, missing {missing}");
        assert_eq!(web_regions_capture_probe(path.as_bytes()).unwrap(),captured(&path),"case {i}, path {path:?}");
        // As in split_drafts, a later route with a duplicate name wins.
        let names=[name.as_str(),path.as_str(),"b","f",if i%7==0 {&name} else {"α"}];
        let reference:std::collections::BTreeMap<_,_>=names.iter().copied().enumerate()
            .map(|(index,key)|(key,index as u32+1)).collect();
        let mut store=String::new();
        let mut offsets=vec![0];
        for key in names {store.push_str(key);offsets.push(store.len() as u32);}
        let mut table=[u32::MAX;11];
        let written=web_regions_route_table(store.as_bytes(),&offsets,&mut table).unwrap();
        assert_eq!(written,table.len() as i64,"case {i} {names:?}");
        let key=if i%6==5 {"missing"} else {names[i as usize%5]};
        let actual=web_regions_route_lookup(store.as_bytes(),&offsets,&table,key.as_bytes()).unwrap();
        assert_eq!(actual,reference.get(key).copied().unwrap_or(0),"case {i} {names:?} key {key:?}");
        cases+=1;
    }
    for byte in 0..=255u8 {
        assert!(!web_regions_literal_route(b"a",&[b'/',byte],false).unwrap() || byte.is_ascii_alphanumeric() || matches!(byte,b'_'|b'-'));
        if byte>=128 {assert!(!web_regions_literal_route(&[byte],b"/",false).unwrap());}
    }
    println!("{cases}");
}
