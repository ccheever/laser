// Child test module of expr in a scratch copy. The crate bodies are unchanged.
use super::*;
use std::fmt::Write;
fn hex(s: &str) -> String {
    s.bytes().map(|b| format!("{b:02x}")).collect()
}

#[test]
fn lower_vectors() {
    let mut rows = String::new();
    for f in Stdlib::ALL {
        writeln!(rows,"call {} {} {} {}",f as u8,call_check(f) as u32,
                 call_can_refuse(f) as u8,function_helper(f).map_or(17,|h|h as u8)).unwrap();
    }
    for h in Helper::ALL {
        writeln!(rows,"source {} {}",h as u8,hex(h.source())).unwrap();
    }
    writeln!(rows,"source 17 {}",hex(Helper::measure_value())).unwrap();
    let mut masks: Vec<u32> = (0..17).map(|i| 1<<i).collect();
    masks.extend([0,0x1ffff,0x60,9,1<<12,1<<11]);
    let mut seed = 1196u32;
    for _ in 0..8 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        masks.push(seed & 0x1ffff);
    }
    for (i,mask) in masks.into_iter().enumerate() {
        let mut bits = Helpers::default();
        for h in Helper::ALL {
            if mask & (1 << h as u8) != 0 {
                bits=bits.union(Helpers::default().with(h));
            }
        }
        for j in 0..if mask==0x1ffff {4} else {1} {
            let flags=(i+j)%4;
            let js=bits.definitions(flags&1!=0,flags&2!=0).unwrap();
            writeln!(rows,"defs {mask} {flags} {}",hex(&js)).unwrap();
        }
    }
    for (a,b) in [("",""),("c1","s0"),("α","🙂"),("a,b","[1,2]")] {
        writeln!(rows,"concat {} {} {} {}",hex(a),hex(b),hex(&concat_fits(a,b)),hex(&checked_concat(a,b))).unwrap();
    }
    let files = [("",vec![]),("index.html",b"hello".to_vec()),("é",vec![0,255,4])];
    for n in [0,1,2,3,39,40,41,47,48,49,112,513] {
        let mut map=std::collections::BTreeMap::new();
        if n<=3 {
            for (k,v) in &files[..n] { map.insert(k.to_string(),v.clone()); }
        } else {
            map.insert(String::new(),(0..n).map(|i|i as u8).collect());
        }
        let data=crate::witness::canonical_artifact_bytes(&map);
        writeln!(rows,"file {n} {} {}",data.iter().map(|b|format!("{b:02x}")).collect::<String>(),
                 crate::witness::canonical_artifact_digest(&map)).unwrap();
    }
    include!("more.rs");
    include!("bodies.rs");
    include!("extra.rs");
    std::fs::write(std::env::var("WEB_VECTORS").unwrap(),rows).unwrap();
}
