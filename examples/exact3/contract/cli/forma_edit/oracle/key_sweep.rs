// The same input bytes feed std::path::Path and the linked K table.
// Non-UTF8 bytes, including each possible single byte, are OS keys.
#[path="abi/forma_edit.rs"] mod fe;
use std::{collections::BTreeMap,ffi::OsStr,os::unix::ffi::OsStrExt,path::Path};
fn compare<K:Ord>(items:impl Iterator<Item=K>, insert:usize, last:bool)->Vec<u32> {
    let mut index=BTreeMap::new();
    items.enumerate().map(|(i,k)|{
        if i>=insert {return *index.get(&k).unwrap_or(&u32::MAX)}
        let value=i as u32+17;
        if last {index.insert(k,value);value} else {*index.entry(k).or_insert(value)}
    }).collect()
}
fn check(keys:&[Vec<u8>], insert:usize, paths:bool,last:bool)->usize {
    let expected=if paths {
        compare(keys.iter().map(|s|Path::new(OsStr::from_bytes(s))),insert,last)
    } else {compare(keys.iter(),insert,last)};
    let mut data=vec![];
    let mut rows=vec![];
    for (i,k) in keys.iter().enumerate(){
        let start=data.len() as u32;
        data.extend_from_slice(k);
        rows.extend([start,data.len() as u32,17+i as u32]);
    }
    let mut dst=vec![0;keys.len()];
    let mut slots=vec![u64::MAX;2*insert];
    let n=fe::cli_fe_keys(&mut data,&rows,insert as u32,paths,last,&mut slots,&mut dst);
    assert_eq!(n,Ok(1+keys.len() as i64),"{keys:?} {insert} {paths} {last}");
    assert_eq!(dst,expected,"{keys:?} {insert} {paths} {last}");
    expected[insert..].iter().filter(|&&x|x!=u32::MAX).count()
}
fn main() {
    let count:usize=std::env::args().nth(1).unwrap().parse().unwrap();
    let mut rng=0x8157f3dau32;
    let mut pick=|n:usize|{rng^=rng<<13;rng^=rng>>17;rng^=rng<<5;rng as usize%n};
    let parts:&[&[u8]]=&[b"",b"/",b".",b"../",b"./",b"/./",b"a/",b"b",b"//",b"..",b"a",b"\0",b"\xff",b"\n",b"\xc3\xa9"];
    let mut hits=[0;2];
    for case in 0..count {
        let mut keys:Vec<Vec<u8>>=vec![];
        for i in 0..pick(10) {
            let mut key=Vec::new();
            if i>0 && pick(3)!=0 {
                key=keys[pick(i)].clone();
                if pick(2)!=0{key.extend(b"//./")}
            } else {
                for _ in 0..pick(9) {key.extend_from_slice(parts[pick(parts.len())]);}
                if pick(5)==0{key.push(pick(256) as u8)}
            }
            keys.push(key);
        }
        let paths=case%2==0;
        hits[paths as usize]+=check(&keys,pick(keys.len()+1),paths,pick(2)!=0);
    }
    for c in 0..=255 {check(&[vec![c],vec![c,47,46]],1,true,false);}
    let large=vec![b'x';131072];
    check(&[large.clone(),large],1,true,false);
    println!("{count} {} {}",hits[0],hits[1]);
}
