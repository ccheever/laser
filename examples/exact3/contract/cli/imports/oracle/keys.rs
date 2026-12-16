use std::path::Path;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::collections::BTreeMap;
#[path="abi/name_table.rs"] mod keys;
fn order<'a,T:Ord+?Sized+'a>(data:impl Iterator<Item=&'a T>)->(Vec<u32>,Vec<u32>) {
    let mut rows=BTreeMap::new();
    let ids=data.enumerate().map(|(i,key)|*rows.entry(key).or_insert(i as u32)).collect();
    (ids,rows.into_values().collect())
}
fn hex(b:&[u8])->String { b.iter().map(|v|format!("{v:02x}")).collect() }
fn main(){
    let n:usize=std::env::args().nth(1).unwrap().parse().unwrap();
    let record=std::env::args().any(|v|v=="--record");
    let mut seed=9357u64;
    let mut next=|k:usize|{
        seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed>>32) as usize%k
    };
    let parts:&[&[u8]]=&[b"",b"/",b"//",b"/./",b"/../",b"a",b"z",b"b",b"../",b"./",b".",b".z",b"\xff",b"\0",b"\r\n",b"\n","é".as_bytes(),b"//a",b"a/"];
    let mut comparisons=0usize;
    for sample in 0..n {
        let mut inputs:Vec<Vec<u8>>=Vec::new();
        for _ in 0..next(13) {
            let mut k=vec![];
            if !inputs.is_empty() && next(4)==0 {
                k=inputs[next(inputs.len())].clone();
            } else {
                for _ in 0..next(7) {
                    k.extend_from_slice(parts[next(parts.len())]);
                }
                if next(8)==0 {k.push(next(256) as u8)}
            }
            inputs.push(k);
        }
        if sample<256 {inputs.push(vec![sample as u8]);}
        if sample==0 {inputs=vec![vec![],vec![0],vec![47],vec![46],b"..".to_vec(),b"./".to_vec(),b"a".to_vec(),b"a/.".to_vec(),b"//".to_vec(),b"a/..".to_vec()]}
        if sample==1 {inputs=vec![]}
        let mut bytes=vec![];
        let ends:Vec<_>=inputs.iter().map(|b|{bytes.extend_from_slice(b);bytes.len() as u32}).collect();
        for paths in [false,true] {
            let (want,sorted)=if paths {order(inputs.iter().map(|s|Path::new(OsStr::from_bytes(s))))}
                else {order(inputs.iter().map(Vec::as_slice))};
            let mut ids=vec![u32::MAX;inputs.len()];
            let mut result=ids.clone();
            let size=keys::cli_import_ids(paths,&bytes,&ends,&mut ids,&mut result).unwrap();
            assert_eq!(size,sorted.len() as i64,"{sample} {paths} {inputs:?}");
            result.truncate(size as usize);
            assert_eq!((&ids,&result),(&want,&sorted),"{sample} {paths} {inputs:?}");
            if record {println!("{paths}\t{}\t{ends:?}\t{want:?}\t{sorted:?}",hex(&bytes));}
            comparisons+=1;
        }
    }
    if !record {println!("{n} tables {comparisons} comparisons");}
}
