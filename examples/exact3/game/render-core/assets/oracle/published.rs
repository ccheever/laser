#![allow(dead_code, unused_variables, unused_imports)]
include!(concat!(env!("OUT_DIR"), "/original.rs"));
mod k { include!("abi/unit.rs"); }
include!("ranges.rs");

fn main() {
    let mut seed=0x1739a91u32;
    let mut next=|| {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed>>8
    };
    let mut g=Geometry::new("asset",&[VertexFormat::Float32],vec![0;512],Some((0..128).collect()));
    let mut cache=Reaches::default();
    let mut hits=0usize;
    let mut writes=0usize;
    let headers:Vec<_>=(0..4).map(|i|k::rc_registration_new(99,i).unwrap()).collect();
    let mut expected=Vec::new();
    let mut actual=[0;32];
    for step in 0..1_000_000 {
        if next()%127==0 {
            g.write_indices(next()%128,&[next()%128]);
            cache.clear(2);
            writes+=1;
        }
        let first=next()%129;
        let n=next()%(129-first).min(5);
        let answer=g.reach(first,n);
        let m=g.indices.as_ref().unwrap();
        let mut miss=false;
        let got=cache.query(g.elements,first,n,||{
            miss=true;
            k::rc_geometry_reach(m.bytes(first,first+n),first,n,m.stride() as u32).unwrap()
        });
        assert_eq!(((got>>32) as u32,got as u32),answer,"range {step}");
        hits+=usize::from(!miss);
        let counts=[next()%8,next()%8,next()%8,next()%8];
        let count=(next()%5) as usize;
        expected.clear();
        for (slot,&total) in counts[..count].iter().enumerate() {
            expected.extend((0..total).map(|i|(slot as u64)<<32 | i as u64));
        }
        let total=k::rc_assets_catalog(&headers[..count],&counts[..count],99,&mut actual).unwrap();
        assert_eq!(expected.as_slice(),&actual[..total as usize],"catalog {step}");
        let wanted=(next()%32) as usize;
        let mut matched=[0u8;32];
        matched[wanted]=1;
        let answer=expected.get(wanted).copied().unwrap_or(u64::MAX);
        let selected=k::rc_assets_route(&headers[..count],&counts[..count],
            &matched[..expected.len()],count as u32,99).unwrap();
        assert_eq!(selected,answer,"route {step}");
    }
    assert!(hits>1000 && writes>1000);
    println!("1000000 {hits} {writes}");
}
