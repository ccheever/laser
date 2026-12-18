//! @ref LLP 0050.001.002#price-the-same-boundary
#![allow(dead_code, unused_imports, unexpected_cfgs)]
mod bounded;
mod consumers;
mod cut;
#[cfg(feature = "followup")]
mod delta;
#[cfg(feature = "followup")]
mod delta_forced;
mod exact;
mod forced;
mod full;
mod guard;
mod omit;
mod original;
mod pairs;
mod portable;
mod scheduled;
mod skip;
mod solvers;
mod store;
mod swap;
#[cfg(feature = "followup")]
mod unrolled;

use control::analyze::{
    self as a, FuncAnalysis,
    flow::{self, Graph, State},
};
use solvers::{Worker, rust};
use std::hint::black_box;

fn rows(graphs: &[Graph], worker: Worker) -> impl FnMut() + '_ {
    let mut scratch: Vec<_> = graphs.iter().map(Graph::empty).collect();
    move || {
        for (g, s) in graphs.iter().zip(&mut scratch) {
            for v in &mut *s {
                v.fill([0; 4]);
            }
            let passes = worker(g, s, g.budget());
            assert!((1..=g.budget()).contains(&passes));
            black_box(&*s);
        }
    }
}

type Live = (State, std::collections::BTreeMap<usize, usize>);
fn integrated(f: &FuncAnalysis, worker: Option<Worker>) -> Live {
    if let Some(call) = worker {
        let (g, map) = flow::prepare(&f.insts, &f.handlers, f.meta.num_regs).unwrap();
        let mut s = g.empty();
        let passes = call(&g, &mut s, g.budget());
        assert!((1..=g.budget()).contains(&passes));
        (s, map)
    } else {
        let (x, y, map) = a::isolated(f);
        (
            [x, y].map(|v| v.into_iter().map(|r| r.words()).collect()),
            map,
        )
    }
}

fn live(base: &[FuncAnalysis], method: Option<Worker>) -> impl FnMut() + '_ {
    move || {
        for f in base {
            black_box(integrated(f, method));
        }
    }
}

#[cfg(feature = "pcs")]
fn consume(code: &[u8], pcs: &mut [u32]) {
    let r = bounded::decode_pcs(code, pcs).unwrap();
    assert_eq!(r.status, 0);
    let starts = &pcs[..r.count as usize];
    black_box(starts.iter().map(|&x| u64::from(x)).sum::<u64>());
}

fn main() {
    let mut args = std::env::args().skip(1);
    let action = args.next().unwrap();
    let check = action == "check";
    if check {
        consumers::scans();
        consumers::wires();
        solvers::fixtures();
        a::exception_case();
        a::self_edge();
    }
    for arg in args {
        let name = if arg.contains("mini-react") {
            "mini"
        } else {
            "dashboard"
        };
        let bytes = std::fs::read(arg).unwrap();
        let m = ibex_bc::verify_module_header(&bytes).unwrap();
        let ids = 0..m.header.num_functions;
        let base: Vec<_> = ids
            .clone()
            .map(|id| a::analyze_function(&m, id).unwrap())
            .collect();
        let graphs: Vec<_> = base
            .iter()
            .map(|f| {
                flow::prepare(&f.insts, &f.handlers, f.meta.num_regs)
                    .unwrap()
                    .0
            })
            .collect();
        if check {
            let (mut visits, mut adjacent, mut steps, mut bytes) = (0, 0, 0, 0);
            for (id, (f, g)) in ids.zip(base.iter().zip(&graphs)) {
                let code = m.function_code(&m.function_meta(id).unwrap()).unwrap();
                bytes += code.len();
                for cap in [
                    0,
                    f.insts.len().saturating_sub(1),
                    f.insts.len(),
                    code.len(),
                ] {
                    consumers::decoder(code, cap);
                }
                let passes = solvers::check(g, Some(a::trace(f)));
                for (i, &[x, y, lo, hi]) in g.rows.iter().enumerate() {
                    if x as usize == 4 * (i + 1) && y == u32::MAX && lo == hi {
                        adjacent += passes;
                    }
                }
                steps += passes;
                visits += passes * g.rows.len();
                let original = integrated(f, None);
                assert_eq!(original.1, f.pc_to_idx);
                for call in [
                    rust::<false> as Worker,
                    solvers::scheduled,
                    #[cfg(feature = "followup")]
                    solvers::unrolled,
                    #[cfg(feature = "followup")]
                    solvers::delta,
                    #[cfg(feature = "followup")]
                    solvers::masked::<false>,
                    #[cfg(feature = "control_c")]
                    solvers::checked_c,
                    solvers::guard,
                    solvers::exact,
                ] {
                    assert_eq!(integrated(f, Some(call)), original);
                }
            }
            println!(
                "{name} functions {} code {bytes} passes {steps} visits {visits} adjacent {adjacent}",
                base.len()
            );
            continue;
        }
        #[cfg(feature = "pcs")]
        {
            let bodies: Vec<_> = (0..m.header.num_functions)
                .map(|id| m.function_code(&m.function_meta(id).unwrap()).unwrap())
                .collect();
            #[cfg(feature = "control_c")]
            {
                let mut x = vec![0xa5; bodies.iter().map(|x| x.len()).max().unwrap()];
                let mut y = x.clone();
                pairs::pair(
                    &action,
                    name,
                    "live_decoder",
                    || {
                        for code in &bodies {
                            let r = original::decode_pcs(code, &mut x[..code.len()]).unwrap();
                            assert_eq!(r.status, 0);
                            black_box(
                                x[..r.count as usize]
                                    .iter()
                                    .map(|&x| u64::from(x))
                                    .sum::<u64>(),
                            );
                        }
                    },
                    || {
                        for code in &bodies {
                            consume(code, &mut y[..code.len()]);
                        }
                    },
                );
            }
            let mut retained = vec![0xa5; bodies.iter().map(|x| x.len()).max().unwrap()];
            if action == "memory" {
                println!("retained {name} {}", retained.capacity() * 4);
            }
            pairs::pair(
                &action,
                name,
                "live_pcs",
                || {
                    for code in &bodies {
                        consume(code, &mut vec![0; code.len()]);
                    }
                },
                || {
                    for code in &bodies {
                        consume(code, &mut retained[..code.len()]);
                    }
                },
            );
        }
        #[cfg(feature = "followup")]
        {
            #[cfg(feature = "control_c")]
            {
                for (kind, left, right) in [
                    (
                        "clang",
                        rust::<true> as Worker,
                        solvers::checked_c as Worker,
                    ),
                    ("lowering", solvers::checked_c, solvers::scheduled),
                    ("forced", solvers::scheduled, solvers::forced),
                ] {
                    pairs::pair(
                        &action,
                        name,
                        &format!("rows_{kind}"),
                        rows(&graphs, left),
                        rows(&graphs, right),
                    );
                    pairs::pair(
                        &action,
                        name,
                        &format!("live_{kind}"),
                        live(&base, Some(left)),
                        live(&base, Some(right)),
                    );
                }
            }
            let native = || {
                for f in &base {
                    black_box(a::isolated(f));
                }
            };
            pairs::pair(
                &action,
                name,
                "live_native",
                native,
                live(&base, Some(solvers::scheduled)),
            );
            pairs::pair(&action, name, "live_convert", native, live(&base, None));
            for (kind, left, right) in [
                ("split", rust::<true> as Worker, solvers::unrolled as Worker),
                ("delta", solvers::masked::<true>, solvers::delta),
                ("kchange", solvers::scheduled, solvers::delta),
                ("rchange", rust::<true>, solvers::masked::<true>),
            ] {
                pairs::pair(
                    &action,
                    name,
                    &format!("rows_{kind}"),
                    rows(&graphs, left),
                    rows(&graphs, right),
                );
            }
            for (kind, left, right) in [
                (
                    "split",
                    rust::<false> as Worker,
                    solvers::unrolled as Worker,
                ),
                ("delta", solvers::masked::<false>, solvers::delta),
                ("kchange", solvers::scheduled, solvers::delta),
                ("rchange", rust::<false>, solvers::masked::<false>),
                ("validate", rust::<false>, rust::<true>),
                ("checked", rust::<true>, solvers::scheduled),
            ] {
                pairs::pair(
                    &action,
                    name,
                    &format!("live_{kind}"),
                    live(&base, Some(left)),
                    live(&base, Some(right)),
                );
            }
        }
        for (kind, left, right) in [
            ("rust", rust::<true> as Worker, solvers::scheduled as Worker),
            ("noise", rust::<true>, rust::<true>),
            ("guard", solvers::exact, solvers::guard),
            ("baseline", solvers::exact, solvers::scheduled),
        ] {
            pairs::pair(
                &action,
                name,
                &format!("rows_{kind}"),
                rows(&graphs, left),
                rows(&graphs, right),
            );
        }
        for (kind, left, right) in [
            (
                "rust",
                Some(rust::<false> as Worker),
                solvers::scheduled as Worker,
            ),
            ("shipping", None, solvers::scheduled),
            ("noise", Some(rust::<false>), rust::<false>),
            ("guard", Some(solvers::exact), solvers::guard),
            ("baseline", Some(solvers::exact), solvers::scheduled),
        ] {
            pairs::pair(
                &action,
                name,
                &format!("live_{kind}"),
                live(&base, left),
                live(&base, Some(right)),
            );
        }
    }
}
