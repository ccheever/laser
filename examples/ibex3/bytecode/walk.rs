//! @ref LLP 0046.037#evaluation — independent full engine and solver controls.
#![allow(dead_code, unused_imports, unexpected_cfgs)]
mod carry;
mod exact;
#[cfg(feature = "indexed")]
mod join_compare;
mod pairs;
mod plain;
mod portable;
#[cfg(feature = "broad")]
mod prior;
mod replay;
#[cfg(feature = "sweep")]
mod sweep_compare;
mod walk_checks;
#[cfg(feature = "whole")]
mod whole;

use control::analyze::{
    self as a,
    flow::{self, Graph, State},
};
use std::hint::black_box;
type Solver = fn(&Graph, &mut State, u64) -> u64;

macro_rules! solver {
    ($name:ident) => {
        fn $name(g: &Graph, s: &mut State, limit: u64) -> u64 {
            let [incoming, after] = s;
            $name::solve(
                g.rows.as_flattened(),
                g.edges.as_flattened(),
                g.defs.as_flattened(),
                g.uses.as_flattened(),
                incoming.as_flattened_mut(),
                after.as_flattened_mut(),
                limit,
            )
            .unwrap()
        }
    };
}
solver!(plain);
solver!(carry);
solver!(portable);
solver!(exact);
solver!(replay);
#[cfg(feature = "broad")]
solver!(prior);
#[cfg(feature = "whole")]
solver!(whole);
const SOLVERS: &[Solver] = &[
    #[cfg(feature = "whole")]
    whole,
    #[cfg(feature = "whole")]
    flow::scheduled,
    #[cfg(feature = "sweep")]
    sweep_compare::solve::<0>,
    #[cfg(feature = "sweep")]
    sweep_compare::solve::<1>,
    #[cfg(feature = "sweep")]
    sweep_compare::solve::<2>,
    #[cfg(feature = "broad")]
    prior,
    plain,
    carry,
    portable,
    exact,
    replay,
    flow::solve::<false, true>,
    flow::solve::<true, true>,
];

// Both sides clear and consume the same buffers each time.
fn repeat(graphs: &[Graph], solver: Solver) -> impl FnMut() + '_ {
    let mut scratch = graphs.iter().map(Graph::empty).collect::<Vec<_>>();
    move || {
        for (g, s) in black_box(graphs).iter().zip(&mut scratch) {
            for c in s.iter_mut() {
                c.fill([0; 4]);
            }
            let count = solver(g, s, g.budget());
            assert!((1..=g.budget()).contains(&count));
            black_box(&*s);
        }
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let action = args.next().unwrap();
    let check = action == "check";
    if check {
        walk_checks::cases();
        #[cfg(feature = "sweep")]
        sweep_compare::cases();
    }
    for arg in args {
        let p = std::path::Path::new(&arg);
        let name = p.file_stem().unwrap().to_str().unwrap();
        let bytes = std::fs::read(p).unwrap();
        let m = ibex_bc::verify_module_header(&bytes).unwrap();
        let ids = 0..m.header.num_functions;
        let base = ids
            .clone()
            .map(|id| a::analyze_function(&m, id).unwrap())
            .collect::<Vec<_>>();
        let graphs = base
            .iter()
            .map(|f| {
                flow::prepare(&f.insts, &f.handlers, f.meta.num_regs)
                    .unwrap()
                    .0
            })
            .collect::<Vec<_>>();
        let mut expected = vec![];
        if check {
            let (mut total, mut hits, mut fast, mut steps) = (0, 0, 0, 0);
            let mut histogram = std::collections::BTreeMap::new();
            #[cfg(feature = "indexed")]
            let mut stretches = [
                std::collections::BTreeMap::new(),
                std::collections::BTreeMap::new(),
            ];
            for (id, (f, g)) in ids.clone().zip(base.iter().zip(&graphs)) {
                let rust = ibex_aot::analyze::analyze_function(&m, id).unwrap();
                let want = [rust.live_in, rust.live_after]
                    .map(|v| v.into_iter().map(|r| r.words()).collect::<Vec<_>>());
                let log = a::trace(f);
                assert_eq!(log.last(), Some(&want));
                assert_eq!(f.pc_to_idx, rust.pc_to_idx);
                walk_checks::check(g, Some(&log));
                *histogram.entry(log.len()).or_insert(0usize) += 1;
                total += log.len() * g.rows.len();
                steps += log.len();
                for (i, &[a, b, s, e]) in g.rows.iter().enumerate() {
                    if a != u32::MAX && b == u32::MAX && s == e {
                        fast += log.len();
                        if a as usize == 4 * (i + 1) {
                            hits += log.len();
                        }
                    }
                }
                #[cfg(feature = "indexed")]
                for (mode, hist) in stretches.iter_mut().enumerate() {
                    let mut len = 0usize;
                    for (i, &[a, b, s, e]) in g.rows.iter().enumerate() {
                        let next = 4 * (i + 1);
                        if s == e
                            && ((a as usize == next && b == u32::MAX)
                                || (mode == 1 && a != u32::MAX && b as usize == next))
                        {
                            len += 1;
                        } else if len > 0 {
                            *hist.entry(len).or_insert(0usize) += log.len();
                            len = 0;
                        }
                    }
                    assert_eq!(len, 0);
                }
                expected.push(want);
            }
            #[cfg(feature = "indexed")]
            for hist in stretches {
                println!(
                    "runs {name} {} {} {hist:?}",
                    hist.values().sum::<usize>(),
                    hist.iter().map(|(k, v)| k * v).sum::<usize>()
                );
            }
            let graph_bytes: usize = graphs
                .iter()
                .map(|g| g.rows.len() * 80 + g.edges.len() * 8)
                .sum();
            let scratch: usize = graphs.iter().map(|g| g.rows.len() * 64).sum();
            println!(
                "storage {name} {graph_bytes} bytes of flat inputs, {scratch} bytes of scratch"
            );
            println!(
                "{name} {total} rows {fast} single {hits} fallthrough {steps} passes {histogram:?}"
            );
        }
        macro_rules! measure {
            ($case:expr,$l:expr,$r:expr) => {
                if !check {
                    pairs::pair(&action, name, $case, $l, $r)
                }
            };
        }
        let flat = flow::solve::<false, true>;
        let carried = flow::solve::<true, true>;
        let vector_ref: Solver = if cfg!(feature = "broad") {
            carried
        } else {
            flat
        };
        let prepared: Solver = if cfg!(feature = "broad") {
            flow::solve::<true, false>
        } else {
            flow::solve::<false, false>
        };
        for (label, left, right) in [
            #[cfg(feature = "whole")]
            ("rows_whole", flow::scheduled as Solver, whole as Solver),
            #[cfg(feature = "whole")]
            ("rows_whole_carry", carried as Solver, whole as Solver),
            #[cfg(feature = "whole")]
            ("rows_whole_k", carry as Solver, whole as Solver),
            #[cfg(feature = "whole")]
            ("rows_whole_indexed", exact as Solver, whole as Solver),
            #[cfg(feature = "whole")]
            (
                "rows_whole_hand",
                sweep_compare::solve::<1> as Solver,
                whole as Solver,
            ),
            #[cfg(feature = "sweep")]
            (
                "rows_split",
                sweep_compare::solve::<0> as Solver,
                portable as Solver,
            ),
            #[cfg(feature = "sweep")]
            (
                "rows_split_exact",
                sweep_compare::solve::<0> as Solver,
                exact as Solver,
            ),
            #[cfg(feature = "sweep")]
            (
                "rows_hand",
                sweep_compare::solve::<1> as Solver,
                exact as Solver,
            ),
            #[cfg(feature = "sweep")]
            (
                "rows_vector",
                sweep_compare::solve::<2> as Solver,
                exact as Solver,
            ),
            #[cfg(feature = "sweep")]
            ("rows_second", exact as Solver, replay as Solver),
            #[cfg(feature = "sweep")]
            ("rows_unsplit", carry as Solver, exact as Solver),
            #[cfg(all(feature = "broad", not(feature = "proved_reverse")))]
            ("rows_broad", prior as Solver, carry as Solver),
            #[cfg(feature = "proved_reverse")]
            (
                if cfg!(feature = "indexed") {
                    "rows_join"
                } else {
                    "rows_mask"
                },
                prior as Solver,
                exact as Solver,
            ),
            #[cfg(feature = "broad")]
            ("rows_body", carry as Solver, portable as Solver),
            ("rows_noise", flat as Solver, flat as Solver),
            ("rows_plain", flat, plain),
            ("rows_carry", carried, carry),
            ("rows_portable", vector_ref, portable),
            ("rows_exact", vector_ref, exact),
            ("rows_replay", vector_ref, replay),
            ("rows_words", portable, exact),
            ("rows_local", plain, carry),
            ("rows_rust", flat, carried),
            ("rows_internal", prepared, exact),
        ] {
            measure!(label, repeat(&graphs, left), repeat(&graphs, right));
        }
        let reset = || {
            let mut s = graphs.iter().map(Graph::empty).collect::<Vec<_>>();
            move || {
                for state in &mut s {
                    for col in state {
                        col.fill([0; 4]);
                    }
                }
                black_box(&s);
            }
        };
        measure!("rows_clear", repeat(&graphs, flat), reset());
        let prep = || {
            for f in black_box(&base) {
                black_box(a::original_prepare(f));
            }
        };
        measure!("prep_flat", prep, || {
            for f in black_box(&base) {
                black_box(flow::prepare(&f.insts, &f.handlers, f.meta.num_regs).unwrap());
            }
        });
        macro_rules! live {
            ($k:ident,$all:expr) => {
                || {
                    for f in black_box($all) {
                        black_box($k::analyze::isolated(f));
                    }
                }
            };
        }
        macro_rules! analysis {
            ($k:ident) => {
                || {
                    for i in ids.clone() {
                        black_box($k::analyze::analyze_function(black_box(&m), i).unwrap());
                    }
                }
            };
        }
        macro_rules! emit {
            ($k:ident) => {
                || {
                    black_box($k::emit_c_module(black_box(&bytes)).unwrap());
                }
            };
        }
        measure!("live_noise", live!(control, &base), live!(control, &base));
        measure!("analysis_noise", analysis!(ibex_aot), analysis!(ibex_aot));
        measure!("emit_noise", emit!(ibex_aot), emit!(ibex_aot));
        macro_rules! evaluate{
            ($k:ident $(,$ref:ident)?)=>{{
                let all=ids.clone().map(|i|$k::analyze::analyze_function(&m,i).unwrap()).collect::<Vec<_>>();
                if check{
                    $k::analyze::exception_case();$k::analyze::self_edge();
                    for ((f,want),old) in all.iter().zip(&expected).zip(&base){
                        let (x,y,map)=$k::analyze::isolated(f);
                        assert_eq!((&x,&y,&map),(&f.live_in,&f.live_after,&f.pc_to_idx));
                        assert_eq!(&map,&old.pc_to_idx);
                        for (rows,expected) in [&x,&y].iter().zip(want){
                            assert_eq!(rows.iter().map(|s|s.words()).collect::<Vec<_>>(),*expected);
                        }
                    }
                    let c=$k::emit_c_module(&bytes).unwrap();
                    assert!(c==ibex_aot::emit_c_module(&bytes).unwrap());
                    println!("{} same C {} {}",name,stringify!($k),c.len());
                }else{
                    measure!(concat!("live_",stringify!($k)),live!(control,&base),live!($k,&all));
                    measure!(concat!("analysis_",stringify!($k)),analysis!(ibex_aot),analysis!($k));
                    measure!(concat!("emit_",stringify!($k)),emit!(ibex_aot),emit!($k));
                    $(
                        let other=ids.clone().map(|i|$ref::analyze::analyze_function(&m,i).unwrap()).collect::<Vec<_>>();
                        measure!(concat!("live_direct_",stringify!($k)),live!($ref,&other),live!($k,&all));
                        measure!(concat!("analysis_direct_",stringify!($k)),analysis!($ref),analysis!($k));
                        measure!(concat!("emit_direct_",stringify!($k)),emit!($ref),emit!($k));
                        let internal=ids.clone().map(|i|prepared::analyze::analyze_function(&m,i).unwrap()).collect::<Vec<_>>();
                        measure!(concat!("live_internal_",stringify!($k)),live!(prepared,&internal),live!($k,&all));
                        measure!(concat!("analysis_internal_",stringify!($k)),analysis!(prepared),analysis!($k));
                        measure!(concat!("emit_internal_",stringify!($k)),emit!(prepared),emit!($k));
                        let opt=ids.clone().map(|i|tuned::analyze::analyze_function(&m,i).unwrap()).collect::<Vec<_>>();
                        measure!(concat!("live_tuned_",stringify!($k)),live!(tuned,&opt),live!($k,&all));
                        measure!(concat!("analysis_tuned_",stringify!($k)),analysis!(tuned),analysis!($k));
                        measure!(concat!("emit_tuned_",stringify!($k)),emit!(tuned),emit!($k));
                    )?
                }
            }};
        }
        evaluate!(control);
        evaluate!(tuned);
        evaluate!(flat);
        evaluate!(carried);
        evaluate!(prepared);
        evaluate!(kplain, flat);
        evaluate!(kcarry, carried);
        #[cfg(feature = "whole")]
        evaluate!(kwhole, scheduled);
        #[cfg(not(feature = "broad"))]
        {
            evaluate!(kportable, flat);
            evaluate!(kexact, flat);
        }
        #[cfg(feature = "broad")]
        {
            evaluate!(kportable, carried);
            evaluate!(kexact, carried);
        }
    }
}
