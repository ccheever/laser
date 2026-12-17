//! @ref LLP 0046.044#generality-gate — capture the safe Rust control's
//! actual inputs and outputs at each run boundary, outside timing builds.
#![allow(dead_code, unexpected_cfgs)]
mod join_compare;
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

// @ref LLP 0046.044.001#complete-a-traversal-before-reloading-a-field
// Snapshot the exact state visible between the normal and exceptional
// successors. The Rust loop has not yet written this row.
fn handlers(edges: &[[u32; 2]], incoming: &[Row], seed: Row, result: Row) {
    println!(
        "handler {} {} {} => {}",
        slice(edges),
        slice(incoming),
        words(seed),
        words(result)
    );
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

// @ref LLP 0046.044.001#exact-indexed-access — use the checked Rust
// join on noncanonical offsets and on partially filled last blocks.
fn indexed_cases() {
    let mut out = BufWriter::new(std::fs::File::create("indexed.cases").unwrap());
    let show = |a: &[u64]| format!("{a:?}").replace(' ', "");
    let mut observed_edit = false;
    for n in 4..=15 {
        let lo = n % 4;
        let mut defs = [0; 16];
        defs[lo + 4..lo + 8].fill(u64::MAX);
        let uses = std::array::from_fn::<_, 16, _>(|i| 1u64 << i);
        for offset in (0..=16).chain([u32::MAX]) {
            for marker in [0, u32::MAX] {
                let mut rows = [0u32; 16];
                for i in (lo..n).step_by(4) {
                    rows[i] = offset;
                    rows[i + 1] = marker;
                }
                let mut inc = (0..n).map(|i| 1u64 << (32 + i)).collect::<Vec<_>>();
                let mut after = [0x5555; 16];
                let mut state = [0; 8];
                write!(
                    out,
                    "{} {} {} {} {} {lo} {n} {} => ",
                    show(&defs),
                    show(&uses),
                    show(&inc),
                    show(&after),
                    slice(rows.as_chunks::<4>().0),
                    show(&state).trim_matches(['[', ']']).replace(',', " ")
                )
                .unwrap();
                assert_eq!(
                    join_compare::run::<0>(
                        &defs, &uses, &mut inc, &mut after, &rows, lo as u32, n as u32, &mut state
                    ),
                    1
                );
                if n == 12 && offset == 8 && marker == 0 {
                    // Middle row kills the carry. Only reloading the
                    // edited last row can bring bit 8 back at row 0.
                    assert_ne!(inc[0] & (1 << 8), 0);
                    observed_edit = true;
                }
                writeln!(
                    out,
                    "{} {} {}",
                    state.map(|x| x.to_string()).join(" "),
                    show(&inc),
                    show(&after)
                )
                .unwrap();
            }
        }
    }
    assert!(observed_edit);
}

// The two application captures only use lane zero. Compute other
// answers bit by bit, including selectors outside the live set.
fn handler_bits() {
    let mut out = BufWriter::new(std::fs::File::create("edge-bits.cases").unwrap());
    let incoming = [[0, 0, 0, 0], [u64::MAX; 4], [1, 2, 4, 8]];
    let mut emit = |edges: &[[u32; 2]], seed: Row| {
        let mut bits = seed;
        for bit in 0..256u32 {
            let i = (bit / 64) as usize;
            let mask = 1u64 << (bit % 64);
            if edges
                .iter()
                .any(|&[off, skip]| skip != bit && incoming[off as usize / 4][i] & mask != 0)
            {
                bits[i] |= mask;
            }
        }
        writeln!(
            out,
            "{} {} {} => {}",
            slice(edges),
            slice(&incoming),
            words(seed),
            words(bits)
        )
        .unwrap();
    };
    for skip in (0..=256).chain([65535, u32::MAX]) {
        emit(&[[4, skip]], [0; 4]);
    }
    for n in 1..=64 {
        let mut edges = vec![[0, u32::MAX]; n];
        edges[n - 1] = [8, 65];
        emit(&edges, [0, 0, 0, 16]);
    }
}

fn main() {
    handler_bits();
    indexed_cases();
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
