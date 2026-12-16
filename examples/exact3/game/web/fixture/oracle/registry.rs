include!(env!("TINY_ABI"));
use std::collections::BTreeMap;
fn main(){
    let mut seed=720451u32;
    let mut next=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);seed};
    let mut map=BTreeMap::<Vec<u8>,u32>::new();
    let mut cells=[ffi::GwfSlot::default();32];
    let mut bytes=[0u8;512];
    let mut s=ffi::GwfIndex::default();
    let n=std::env::var("N").unwrap().parse::<u32>().unwrap();
    let mut outcomes=[0usize;3];
    for i in 0..n {
        if i%32==0{map.clear();s=ffi::GwfIndex::default();}
        let mut key=vec![0;(next()>>28) as usize];
        for b in &mut key{*b=(next()>>24) as u8;}
        if i%5==0{key=vec![0,255];}
        if i%11==0{key=vec![0];}
        let current=map.len();
        let used=map.keys().map(|k|k.len()).sum::<usize>();
        let cap=if i%7==0 {current} else {current+1};
        let size=used+if i%13==0 {key.len().saturating_sub(1)}else{key.len()};
        let old=cells;
        let before=bytes;
        s=ffi::gwf_insert(s,&mut cells[..cap],&mut bytes[..size],&key).unwrap();
        let found=map.get(&key).copied().unwrap_or(0);
        let refused=found==0&&(current==cap||used+key.len()>size);
        assert_eq!((s.found,s.refused),(found,refused as u32),"case {i} {map:?} {key:?}");
        if refused||found!=0{
            outcomes[1+refused as usize]+=1;
            assert_eq!(cells,old,"case {i}");
            assert_eq!(bytes,before,"case {i}");
        }else{
            outcomes[0]+=1;
            map.insert(key,current as u32+1);
        }
        assert_eq!(s.count as usize,map.len(),"case {i}");
        assert_eq!(s.used as usize,map.keys().map(|v|v.len()).sum::<usize>(),"case {i}");
        for (cell,(k,id)) in cells.iter().zip(&map){
            assert_eq!(cell.handle,*id,"case {i}");
            assert_eq!(&bytes[cell.start as usize..cell.end as usize],k,"case {i}");
        }
    }
    println!("{} {} {}",outcomes[0],outcomes[1],outcomes[2]);
}
