// Inject host parallelism at the point where the workspace obtains it.
// Sizes are actual borrowed slice lengths. Distinct revisions enter the
// private scheduling function exactly as they do after publication dedup.
include!("order.rs");
fn main() {
    inventories();
    let bytes=[0;128];
    let mut seed=0x5eedu32;
    for count in 2..=13 {
        let mut inputs=Vec::new();
        for i in 0..count {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let size=if i<2 {17} else {seed as usize%128};
            inputs.push((((b'z'-i) as char).to_string(),&bytes[..size]));
        }
        let names=inputs.iter().map(|b|b.0.as_str()).collect::<String>();
        let sizes=inputs.iter().map(|b|b.1.len().to_string()).collect::<Vec<_>>().join(",");
        let available=if count%3==0 {1} else {12};
        let (work,total,workers)=order(inputs,available);
        let indices=work.iter().map(|b|names.find(&b.0).unwrap().to_string()).collect::<Vec<_>>().join(",");
        println!("schedule {names} {sizes} {available} {total} {workers} {indices}");
    }
    outcomes();
}

use std::collections::{BTreeMap,BTreeSet};
struct Asset { published_path:String, handle:usize }
fn inventories(){
    for (files,assets) in [("abc",""),("","cab"),("b","ba"),("ab","aa"),("aef","zbyyb"),("f","f"),("abc","ccba"),("adf","bceg")] {
        let f=files.chars().enumerate().map(|(i,s)|(s.to_string(),i+1)).collect();
        let mut a=assets.chars().enumerate().map(|(i,s)|(i,Asset{published_path:s.to_string(),handle:i+1})).collect();
        let rows=collect_names(f,&mut a);
        println!("inventory {files}{assets} {} {}",files.len(),rows);
    }
}
