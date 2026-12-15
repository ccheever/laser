use std::{collections::BinaryHeap, hint::black_box, time::Instant};
use exact_layout::NodeKey;
include!("adapter/heap.rs");

fn main() {
    let mut state=0x532e0d41u32;
    let input:Vec<_>=(0..2048).map(|index| {
        state=state.wrapping_mul(1664525).wrapping_add(1013904223);
        ((state%32) as usize,NodeKey{index,generation:state>>7})
    }).collect();
    let mut rust=BinaryHeap::with_capacity(input.len());
    let mut k=KHeap::default();
    k.reserve(input.len());
    macro_rules! sample {
        ($heap:ident) => {{
            let start=Instant::now();
            let mut hash=0u64;
            for _ in 0..32 {
                for &pair in black_box(&input) { $heap.push(pair); }
                while let Some((level,key))=$heap.pop() {
                    hash=hash.wrapping_mul(31).wrapping_add(level as u64)
                        ^ ((key.index as u64)<<32) ^ (key.generation as u64);
                }
            }
            (start.elapsed().as_nanos(),black_box(hash))
        }};
    }
    println!("pair,rust_ns,k_ns,rust_storage_bytes,k_storage_bytes,hash");
    for i in 0..10 {
        let (a,b)=if i%2==0 {(sample!(rust),sample!(k))} else {
            let b=sample!(k);(sample!(rust),b)
        };
        assert_eq!(a.1,b.1);
        if i>0 { println!("{i},{},{},{},{},{}",a.0,b.0,
            rust.capacity()*size_of::<(usize,NodeKey)>(),k.0.capacity()*8,a.1); }
    }
}
