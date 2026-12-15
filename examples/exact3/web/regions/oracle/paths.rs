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
        cases+=1;
    }
    for byte in 0..=255u8 {
        assert!(!web_regions_literal_route(b"a",&[b'/',byte],false).unwrap() || byte.is_ascii_alphanumeric() || matches!(byte,b'_'|b'-'));
        if byte>=128 {assert!(!web_regions_literal_route(&[byte],b"/",false).unwrap());}
    }
    println!("{cases}");
}
