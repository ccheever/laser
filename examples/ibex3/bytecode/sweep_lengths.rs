//! @ref LLP 0046.041#trial — one terminal, one straight run and two
//! passes. Include graph validation, scanning, return and reduction.
#![allow(dead_code, unexpected_cfgs, unused_imports)]
mod carry;
mod exact;
#[cfg(not(feature = "indexed"))]
mod forced;
#[cfg(feature = "indexed")]
#[path = "prior.rs"]
mod forced;
mod pairs;
mod regular;
use std::hint::black_box;

mod walk_graph;
use ibex_aot::analyze::*;
use ibex_bc::ExceptionHandler;
use std::collections::BTreeMap;
use walk_graph::{Graph, State};
include!("succ.rs");

type Run = fn(&Graph, &mut State) -> u64;
macro_rules! solver {
    ($m:ident) => {
        fn $m(g: &Graph, s: &mut State) -> u64 {
            let [x, y] = s;
            $m::solve(
                g.rows.as_flattened(),
                g.edges.as_flattened(),
                g.defs.as_flattened(),
                g.uses.as_flattened(),
                x.as_flattened_mut(),
                y.as_flattened_mut(),
                g.budget(),
            )
            .unwrap()
        }
    };
}
solver!(exact);
solver!(carry);
solver!(forced);
solver!(regular);

fn compare(mode: &str, name: &str, graphs: &[Graph]) {
    let make = |solve: Run| {
        let mut scratch = graphs.iter().map(Graph::empty).collect::<Vec<_>>();
        for (g, s) in graphs.iter().zip(&mut scratch) {
            let mut want = g.empty();
            let n = walk_graph::solve::<true, true>(g, &mut want, g.budget());
            assert_eq!(solve(g, s), n);
            assert_eq!(*s, want);
        }
        move || {
            for (g, s) in black_box(graphs).iter().zip(&mut scratch) {
                for col in s.iter_mut() {
                    col.fill([0; 4]);
                }
                let n = solve(g, s);
                assert!((1..=g.budget()).contains(&n));
                black_box(&*s);
            }
        }
    };
    for (case, baseline, f) in [
        ("noise", carry as Run, carry as Run),
        ("usual", carry, exact),
        (
            if cfg!(feature = "indexed") {
                "straight"
            } else {
                "checked"
            },
            forced,
            exact,
        ),
        ("grouped", regular, exact),
    ] {
        pairs::pair(mode, name, case, make(baseline), make(f));
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let mode = args.next().unwrap();
    for n in [1, 2, 3, 4, 8, 12, 16, 24, 32, 48, 64, 96, 128, 256] {
        let mut g = Graph {
            rows: vec![[u32::MAX, u32::MAX, 0, 0]; n + 1],
            defs: vec![[0; 4]; n + 1],
            uses: vec![[0; 4]; n + 1],
            edges: vec![],
        };
        for i in 0..=n {
            if i < n {
                g.rows[i][0] = 4 * (i as u32 + 1);
            }
            for j in 0..4 {
                let k = 4 * i + j;
                g.defs[i][j] = (k as u64 + 5).wrapping_mul(0x91758dd19cb87512);
                g.uses[i][j] = 1 << (k % 64);
            }
        }
        assert_eq!(exact(&g, &mut g.empty()), 2);
        compare(&mode, &n.to_string(), &[g]);
    }
    for path in args {
        let data = std::fs::read(&path).unwrap();
        let m = ibex_bc::verify_module_header(&data).unwrap();
        let mut graphs = vec![];
        for id in 0..m.header.num_functions {
            let f = analyze_function(&m, id).unwrap();
            let (g, map) = walk_graph::prepare(&f.insts, &f.handlers, f.meta.num_regs).unwrap();
            let mut s = g.empty();
            assert!(exact(&g, &mut s) > 0);
            assert_eq!(
                s,
                [f.live_in, f.live_after]
                    .map(|col| col.iter().map(|r| r.words()).collect::<Vec<_>>())
            );
            assert_eq!(map, f.pc_to_idx);
            graphs.push(g);
        }
        let name = std::path::Path::new(&path)
            .file_stem()
            .unwrap()
            .to_str()
            .unwrap();
        compare(&mode, name, &graphs);
    }
}
