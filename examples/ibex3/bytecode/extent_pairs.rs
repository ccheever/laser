// @ref LLP 0046.040.002.003#review-revision — compile each copy of
// the same caller against its own generated Rust interface. Never pass
// a view or a validated precondition from one implementation to another.
macro_rules! variant {
    ($case:ident, $binding:literal) => {
        #[allow(dead_code)]
        mod $case {
            use super::*;
            mod hinted {
                include!($binding);
            }
            include!("writer_pairs.rs");

            pub(super) fn with_writer(fs: &[FuncAnalysis]) -> impl FnMut() + '_ {
                written::<false>(fs)
            }

            pub(super) fn with_rust(fs: &[FuncAnalysis]) -> impl FnMut() + '_ {
                written_rust(fs)
            }

            pub(super) fn solve(graphs: &[Graph]) -> impl FnMut() + '_ {
                let mut work = graphs
                    .iter()
                    .map(|g| {
                        let v =
                            hinted::CheckedView::new(g.rows.as_flattened(), g.edges.as_flattened())
                                .unwrap()
                                .unwrap();
                        (v, g.empty())
                    })
                    .collect::<Vec<_>>();
                move || {
                    for (g, (v, s)) in black_box(graphs).iter().zip(&mut work) {
                        let [x, y] = s;
                        x.fill([0; 4]);
                        y.fill([0; 4]);
                        let count = v
                            .quick(
                                g.defs.as_flattened(),
                                g.uses.as_flattened(),
                                x.as_flattened_mut(),
                                y.as_flattened_mut(),
                                g.budget(),
                            )
                            .unwrap();
                        assert!((1..=g.budget()).contains(&count));
                        black_box(&*s);
                    }
                }
            }

            pub(super) fn line(g: &Graph, s: &mut State, _: u64) -> u64 {
                let [x, y] = s;
                hinted::run(
                    g.defs.as_flattened(),
                    g.uses.as_flattened(),
                    x.as_flattened_mut(),
                    y.as_flattened_mut(),
                )
                .unwrap()
            }

            pub(super) fn check(f: &FuncAnalysis, g: &Graph) -> usize {
                let mut a = g.empty();
                let mut b = g.empty();
                assert_eq!(line(g, &mut a, 0), chain(g, &mut b, 0));
                assert_eq!(a, b);
                verify_write(f)
            }
        }
    };
}

variant!(baseline, "view.rs");
variant!(candidate, "hinted.rs");
variant!(proved, "proved.rs");
variant!(prior, "prior.rs");
variant!(current, "current.rs");
variant!(oldreq, "oldreq.rs");
variant!(newreq, "newreq.rs");
variant!(forced, "forced.rs");

pub fn compare_extents() {
    let mut args = std::env::args().skip(1);
    let action = args.next().unwrap();
    if action == "check" {
        fixtures();
        small();
    }
    let mut calls = 0;
    for (app, arg) in args.enumerate() {
        let name = ["mini", "dashboard"][app];
        let bytes = std::fs::read(arg).unwrap();
        let m = ibex_bc::verify_module_header(&bytes).unwrap();
        let funcs = (0..m.header.num_functions)
            .map(|i| super::super::analyze_function(&m, i).unwrap())
            .collect::<Vec<_>>();
        assert_eq!(funcs.len(), [66, 47][app]);
        let graphs = funcs
            .iter()
            .map(|f| {
                flow::prepare(&f.insts, &f.handlers, f.meta.num_regs)
                    .unwrap()
                    .0
            })
            .collect::<Vec<_>>();
        macro_rules! test {
            ($case:ident) => {
                if action == "check" {
                    for (f, g) in funcs.iter().zip(&graphs) {
                        calls += $case::check(f, g);
                    }
                } else {
                    pairs::pair(
                        &action,
                        name,
                        concat!("live_", stringify!($case)),
                        $case::with_writer(&funcs),
                        candidate::with_writer(&funcs),
                    );
                    pairs::pair(
                        &action,
                        name,
                        concat!("rows_", stringify!($case)),
                        $case::solve(&graphs),
                        candidate::solve(&graphs),
                    );
                    pairs::pair(
                        &action,
                        name,
                        concat!("rows_line_", stringify!($case)),
                        rows(&graphs, $case::line, true),
                        rows(&graphs, candidate::line, true),
                    );
                }
            };
        }
        test!(baseline);
        test!(candidate);
        test!(proved);
        test!(prior);
        test!(current);
        test!(oldreq);
        test!(newreq);
        test!(forced);
        if action == "check" {
            continue;
        }
        // Direct pairs for the source with no new requirements.
        macro_rules! compare {
            ($key:literal, $left:ident, $right:ident) => {
                pairs::pair(
                    &action,
                    name,
                    concat!("live_", $key),
                    $left::with_writer(&funcs),
                    $right::with_writer(&funcs),
                );
                pairs::pair(
                    &action,
                    name,
                    concat!("rows_", $key),
                    $left::solve(&graphs),
                    $right::solve(&graphs),
                );
                pairs::pair(
                    &action,
                    name,
                    concat!("rows_line_", $key),
                    rows(&graphs, $left::line, true),
                    rows(&graphs, $right::line, true),
                );
            };
        }
        compare!("inferred", baseline, proved);
        compare!("unhinted", prior, current);
        pairs::pair(
            &action,
            name,
            "live_inferred_same",
            proved::with_rust(&funcs),
            proved::with_writer(&funcs),
        );
        pairs::pair(
            &action,
            name,
            "live_inferred_specialized",
            integrated::<false, false>(&funcs),
            proved::with_writer(&funcs),
        );
        pairs::pair(
            &action,
            name,
            "live_inferred_original",
            original(&funcs, false),
            proved::with_writer(&funcs),
        );
        pairs::pair(
            &action,
            name,
            "live_inferred_facts",
            integrated::<true, false>(&funcs),
            proved::with_writer(&funcs),
        );
        pairs::pair(
            &action,
            name,
            "rows_inferred_rust",
            rows(&graphs, prepared_rust, true),
            proved::solve(&graphs),
        );
        pairs::pair(
            &action,
            name,
            "rows_line_inferred_rust",
            rows(&graphs, chain, true),
            rows(&graphs, proved::line, true),
        );
        macro_rules! live_pair {
            ($name:literal,$left:expr) => {
                pairs::pair(&action, name, $name, $left, candidate::with_writer(&funcs))
            };
        }
        live_pair!("live_same", written_rust(&funcs));
        live_pair!("live_constructed", live(&funcs, prepared_rust, false));
        live_pair!("live_specialized", integrated::<false, false>(&funcs));
        live_pair!("live_kfacts", integrated::<true, false>(&funcs));
        live_pair!("live_original", original(&funcs, false));
        live_pair!("live_base", live(&funcs, base, false));
        pairs::pair(
            &action,
            name,
            "rows_rust",
            rows(&graphs, prepared_rust, true),
            candidate::solve(&graphs),
        );
        pairs::pair(
            &action,
            name,
            "rows_line_rust",
            rows(&graphs, chain, true),
            rows(&graphs, candidate::line, true),
        );
    }
    if action == "check" {
        assert_eq!(calls, 8 * 475);
    }
}
