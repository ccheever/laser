#![allow(unused_variables, dead_code)]
use contract_syntax::{ast, parse};
use std::hint::black_box;
use std::time::Instant;
include!(env!("WALK_LOANS"));
use walk_ffi as k;
include!(env!("WALK_COLLECT"));
#[cfg(walk_memory)]
mod memory;
fn time(iterations: usize, mut call: impl FnMut() -> u32) -> u128 {
    let start = Instant::now();
    for _ in 0..iterations {
        black_box(call());
    }
    start.elapsed().as_nanos()
}
fn main() {
    let file = parse(&std::fs::read_to_string("case0").unwrap()).unwrap();
    let nodes = &file.components[0].view;
    let mut p = Shared {
        deep: true,
        ..Default::default()
    };
    let root = p.nodes(nodes);
    let d = &p.d;
    let mut stack = vec![0; d.rows.len() / 4];
    let mut dst = stack.clone();
    let fold = |prev: u32, next: u32| prev.wrapping_mul(31).wrapping_add(next);
    let rust = || Node::walk(black_box(nodes)).fold(0, |h, n| fold(h, n.span().line));
    let mut lines = vec![0; stack.len()];
    for (&id, n) in &p.nodes {
        lines[id as usize] = n.span().line;
    }
    #[cfg(walk_memory)]
    println!(
        "K stack+output bytes {}, packed rows+cells+ranges+edges+text bytes {}, Rust iterator header bytes {}",
        8 * stack.len(),
        4 * (d.rows.len() + d.ranges.len() + d.edges.len()) + 8 * d.cells.len() + d.bytes.len(),
        std::mem::size_of_val(&Node::walk(nodes))
    );
    let mut laser = || {
        let n = k::cs_walk_collect(
            5,
            black_box(root),
            false,
            &d.rows,
            &d.cells,
            &d.ranges,
            &d.edges,
            &mut stack,
            &mut dst,
        )
        .unwrap();
        dst[..n as usize]
            .iter()
            .fold(0, |h, &i| fold(h, lines[i as usize]))
    };
    let projected = || {
        let mut p = Shared {
            deep: true,
            ..Default::default()
        };
        let root = p.nodes(black_box(nodes));
        let out =
            p.d.collect(5, root)
                .iter()
                .map(|i| p.nodes[i])
                .collect::<Vec<_>>();
        drop(p);
        out.into_iter().fold(0, |h, n| fold(h, n.span().line))
    };
    assert_eq!(laser(), rust());
    assert_eq!(projected(), rust());
    #[cfg(walk_memory)]
    println!(
        "additional peak heap bytes Rust {} prepacked K {} projected K {}",
        memory::peak(rust),
        memory::peak(laser),
        memory::peak(projected)
    );
    #[cfg(not(walk_memory))]
    {
        println!(
            "view-preorder ns per sample, 20000 calls Rust K Rust Rust, 2000 calls Rust projected-K"
        );
        for i in 0..9 {
            let (r, l, a, b) = if i % 2 == 0 {
                (
                    time(20000, rust),
                    time(20000, &mut laser),
                    time(2000, rust),
                    time(2000, projected),
                )
            } else {
                let b = time(2000, projected);
                let a = time(2000, rust);
                let l = time(20000, &mut laser);
                (time(20000, rust), l, a, b)
            };
            println!(
                "{r} {l} {} {} {a} {b}",
                time(20000, rust),
                time(20000, rust)
            );
        }
    }
}
