#![allow(dead_code,unused_imports,unused_variables)]
include!(concat!(env!("OUT_DIR"), "/original.rs"));
mod k { include!("abi/unit.rs"); }
include!("ranges.rs");
use std::{hint::black_box,mem::size_of,time::Instant};
type Key=(u32,u32);
type Bounds=(u32,u32);
type Tree=KeyMap<Key,Bounds>;

#[derive(Default)]
struct Hybrid {
    rows: [(Key, Bounds);4],
    used: usize,
    tree: Tree,
}
impl Hybrid {
    fn reach(&mut self, g:&Geometry, first:u32, n:u32)->Bounds {
        let key=(first,n);
        let at=match self.rows[..self.used].binary_search_by_key(&key,|row|row.0) {
            Ok(i)=>return self.rows[i].1,
            Err(i)=>i,
        };
        if self.used==4 {
            if let Some(&found)=self.tree.get(key) {return found;}
        }
        let m=g.indices.as_ref().unwrap();
        let mut pair=(u32::MAX,0);
        for word in m.bytes(first,first+n).chunks_exact(m.stride()) {
            let index=unpack(word);
            pair=(pair.0.min(index),pair.1.max(index));
        }
        if self.used==4 {
            self.tree.set(key,pair);
        } else {
            self.rows.copy_within(at..self.used,at+1);
            self.rows[at]=(key,pair);
            self.used+=1;
        }
        pair
    }
}

fn run(arm:u32,keys:u32)->(u128,u64,usize) {
    let g=Geometry::new("cache",&[VertexFormat::Float32],vec![0;4*8192],
        Some((0..8192).map(|i|i*71%8192).collect()));
    let mut cache=Reaches::default();
    let mut hybrid=Hybrid::default();
    let before=Instant::now();
    let mut digest=0u64;
    for i in 0..65536 {
        let first=black_box(keys-1-i%keys);
        let count=black_box(3);
        let pair=match arm {
            0=>g.reach(first,count),
            1=>{
                let m=g.indices.as_ref().unwrap();
                let raw=cache.query(g.elements,first,count,||{
                    k::rc_geometry_reach(m.bytes(first,first+count),first,count,m.stride() as u32).unwrap()
                });
                ((raw>>32) as u32,raw as u32)
            }
            _=>hybrid.reach(&g,first,count)
        };
        digest=digest.wrapping_mul(31).wrapping_add((pair.0 as u64)<<32|pair.1 as u64);
    }
    (before.elapsed().as_nanos(),digest,cache.nodes.capacity()*8)
}
fn main(){
    println!("keys,sample,first,rust_ns,k_ns,hybrid_ns,digest,rust_header,k_header,hybrid_header,k_node_capacity_bytes");
    for keys in [4,4096] {
        for i in 0..24 {
            let mut samples=[(0,0,0);3];
            for j in 0..3 {
                let arm=(i+j)%3;
                samples[arm]=run(arm as u32,keys);
            }
            let [a,b,c]=samples;
            assert_eq!(a.1,b.1);
            assert_eq!(a.1,c.1);
            if i>=3 {
                println!("{},{},{},{},{},{},{},{},{},{},{}",keys,i-3,i%3,a.0,b.0,c.0,a.1,
                    size_of::<Tree>(),size_of::<Reaches>(),size_of::<Hybrid>(),b.2);
            }
        }
    }
}
