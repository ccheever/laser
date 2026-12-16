//! @ref LLP 0046.044#generality-gate — capture the safe Rust control's
//! actual inputs and outputs at each run boundary, outside timing builds.
#![allow(dead_code, unexpected_cfgs)]
mod walk_graph;
use ibex_aot::analyze::*;
use ibex_bc::ExceptionHandler;
use std::collections::BTreeMap;
use std::io::{BufWriter, Write};
use walk_graph::{Graph, Row, State};
include!("walk_snapshots.rs");
include!("succ.rs");

fn slice<T: std::fmt::Debug, const N: usize>(rows: &[[T; N]]) -> String {
    format!("{:?}", rows.as_flattened()).replace(' ', "")
}
fn words(row: Row) -> String {
    row.map(|v| v.to_string()).join(" ")
}

fn inside(g: &Graph, i: usize) -> bool {
    let [a, b, h, t] = g.rows[i];
    let next = 4 * (i as u32 + 1);
    h == t && ((a == next && b == u32::MAX) || (a != u32::MAX && b == next))
}
fn before(g: &Graph, i: usize, incoming: &[Row], after: &[Row], previous: Row, changes: Row) {
    if !inside(g, i) || (i + 1 < g.rows.len() && inside(g, i + 1)) {
        return;
    }
    let mut lo = i;
    while lo > 0 && inside(g, lo - 1) {
        lo -= 1
    }
    print!(
        "{} {} {} {} {} {} {} {} {} => ",
        slice(&g.defs),
        slice(&g.uses),
        slice(incoming),
        slice(after),
        slice(&g.rows),
        lo * 4,
        (i + 1) * 4,
        words(previous),
        words(changes)
    );
}
fn finish(g: &Graph, i: usize, incoming: &[Row], after: &[Row], previous: Row, changes: Row) {
    if inside(g, i) && (i == 0 || !inside(g, i - 1)) {
        println!(
            "{} {} {} {}",
            words(previous),
            words(changes),
            slice(incoming),
            slice(after)
        );
    }
}

// Prefix inputs always start empty. The reference takes this snapshot
// directly between Rust passes, before any next-pass updates.
fn whole(g: &Graph, limit: u64, answer: u64, incoming: &[Row], after: &[Row]) {
    let zero = slice(&vec![[0u64; 4]; g.rows.len()]);
    println!(
        "solve {} {} {} {} {zero} {zero} {limit} => {answer} {} {}",
        slice(&g.rows),
        slice(&g.edges),
        slice(&g.defs),
        slice(&g.uses),
        slice(incoming),
        slice(after)
    );
}

fn main() {
    unusual(|g, log| {
        let blank = g.empty();
        whole(g, 0, 0, &blank[0], &blank[1]);
        for (i, [x, y]) in log.iter().enumerate() {
            let n = (i + 1) as u64;
            whole(g, n, if i + 1 == log.len() { n } else { 0 }, x, y);
        }
    });
    let file = std::fs::File::create("scan.cases").unwrap();
    let mut scan = BufWriter::new(file);
    for path in std::env::args().skip(1) {
        let data = std::fs::read(path).unwrap();
        let m = ibex_bc::verify_module_header(&data).unwrap();
        for id in 0..m.header.num_functions {
            let f = analyze_function(&m, id).unwrap();
            let (g, _) = walk_graph::prepare(&f.insts, &f.handlers, f.meta.num_regs).unwrap();
            let mut state = g.empty();
            let all = g.uses.as_flattened().iter().fold(0, |a, &v| a | v);
            writeln!(
                scan,
                "{} {} {} => {all}",
                slice(&g.uses),
                slice(&state[0]),
                slice(&state[1])
            )
            .unwrap();
            whole(&g, 0, 0, &state[0], &state[1]);
            let n = walk_graph::solve::<false, true>(&g, &mut state, g.budget());
            assert!((1..=g.budget()).contains(&n));
            let want = [&f.live_in, &f.live_after]
                .map(|rows| rows.iter().map(|v| v.words()).collect::<Vec<_>>());
            assert_eq!(state, want);
            whole(&g, g.budget(), n, &state[0], &state[1]);
        }
    }
}
