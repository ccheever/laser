include!(concat!(env!("TMPDIR"), "/abi/scene.rs"));
use exact_scene::*;
use std::hint::black_box;
use std::time::Instant;

fn random(state: &mut u32) -> u32 {
    *state = state.wrapping_mul(1664525).wrapping_add(1013904223);
    *state
}

mod reorder;
mod grid;
mod catalogue;
mod producer;
mod index;
mod generated;
fn main() {
    if std::env::args().nth(1).as_deref()==Some("bench") { return bench(); }
    reorder::run();
    grid::run();
    catalogue::run();
    generated::run();
    index::run();
    run_trace();
    let mut seed = 41;
    let mut pairs=0;
    for table in (0..129).chain([u32::MAX]).chain((0..10000).map(|_| random(&mut seed))) {
        pairs+=1;
        assert_eq!(ffi::scene_table_bit(table).unwrap(), Header::table_bit(table));
        let n = Node { node: table, generation: !table, ..Default::default() };
        assert_eq!(ffi::scene_node_key(n.node, n.generation).unwrap(), n.key());
    }
    println!("{pairs} mask and node key pairs matched");
}
fn bench() {
    let mut seed=41;
    let inputs: Vec<_> = (0..1_000_000).map(|_|random(&mut seed)%128).collect();
    for round in 0..10 {
        let mut results = [(0,0); 2];
        for pass in 0..2 {
            let which = (pass+round)%2;
            let start = Instant::now();
            let checksum = if which==0 {
                inputs.iter().map(|&v|black_box(Header::table_bit(black_box(v)))).fold(0, u64::wrapping_add)
            } else {
                inputs.iter().map(|&v|black_box(ffi::scene_table_bit(black_box(v)).unwrap())).fold(0, u64::wrapping_add)
            };
            results[which] = (start.elapsed().as_nanos(),checksum);
        }
        assert_eq!(results[0].1, results[1].1);
        println!("mask {round} {} {}",results[0].0,results[1].0);
    }
}

fn run_trace() {
    let (ops,values,expected)=producer::reference(10000);
    let mut got=vec![0;expected.len()];
    assert!(ffi::scene_producer_trace(&ops,&values,&mut got).unwrap());
    for (i,(a,b)) in expected.chunks_exact(6).zip(got.chunks_exact(6)).enumerate() {
        assert_eq!(a,b,"step {i}");
    }
    println!("{} producer transitions matched",ops.len());
}
