#[allow(dead_code,unused_imports)] #[path="fontsabi/fonts.rs"] mod fonts;
use std::collections::BTreeMap;
fn main() {
    let mut f=fonts::host::Session::new(2).unwrap();
    f.create(0).unwrap();
    f.create(1).unwrap();
    let mut key=[0xabc;2];
    assert!(!f.font_add(0,1,1,0).unwrap());
    assert_eq!(f.font_read(0,0,&mut key).unwrap(),0);
    assert_eq!(f.font_pop(0).unwrap(),0);
    let mut seed=0x13e8u32;
    let mut map=BTreeMap::new();
    let mut n=0usize;
    let rounds=std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    while n<rounds {
        for j in 0..32u32 {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let face=match j%5 {0=>0,1=>u32::MAX,_=>seed%11};
            let size=match j%8 {0=>0,1=>0x80000000,2=>0x7fc00001,3=>0x7f800000,4=>0xff800000,5=>1,_=>seed};
            let h=0x8000000012340000u64+n as u64;
            let prev=map.get(&(face,size)).copied().unwrap_or(0);
            assert_eq!(f.font_get(0,face,size).unwrap(),prev,"get {n} {face} {size}");
            assert_eq!(f.font_add(0,face,size,h).unwrap(),prev==0,"add {n} {face} {size}");
            map.entry((face,size)).or_insert(h);
            assert!(!f.font_add(0,face,size,1).unwrap());
            assert_eq!(f.font_get(0,face,size).unwrap(),map[&(face,size)]);
            assert_eq!(f.font_get(1,face,size).unwrap(),0);
            n+=1;
        }
        assert_eq!(f.font_read(0,0,&mut key[..1]).unwrap(),0);
        assert_eq!(f.font_read(0,map.len() as u32,&mut key).unwrap(),0);
        for (i,(&(face,size),&h)) in map.iter().enumerate() {
            assert_eq!(f.font_read(0,i as u32,&mut key).unwrap(),h);
            assert_eq!(key,[face,size]);
        }
        while let Some((_,h))=map.pop_last() {assert_eq!(f.font_pop(0).unwrap(),h);}
        assert_eq!(f.font_pop(0).unwrap(),0);
    }
    println!("{n}");
}
