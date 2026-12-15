use exact_pkg_clipboard::*;
use serde_json::{json,Value};

fn main(){
    let fixtures:Value=serde_json::from_str(include_str!("../vectors/sanitize.json")).unwrap();
    let mut inputs=vec![vec![],b"123456789".to_vec(),(0..=255).collect()];
    for p in fixtures["png"].as_array().unwrap() {
        for c in p["chunks"].as_array().unwrap(){
            let mut v=c[0].as_str().unwrap().as_bytes().to_vec();
            let hex=c[1].as_str().unwrap();
            v.extend((0..hex.len()).step_by(2).map(|i|u8::from_str_radix(&hex[i..i+2],16).unwrap()));
            inputs.push(v);
        }
    }
    let mut seed=817u32;
    for n in [1,4,7,31,128]{
        inputs.push((0..n).map(|_|{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223); (seed>>24) as u8}).collect());
    }
    inputs.sort(); inputs.dedup();
    for v in inputs{println!("{}",json!(["crc",v,crc32_ieee(&v)]));}
}
