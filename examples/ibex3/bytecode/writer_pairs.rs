// @ref LLP 0046.040.002.002#reviewed-design — this extends borrowed_pairs
// in the disposable build. Both links inline step. The view module keeps
// the original validator. Only hinted has the writer and revised scan.
type Map = BTreeMap<usize, usize>;

fn write_graph<'a, const BOTH: bool>(
    f: &FuncAnalysis,
    rows: &'a mut Vec<[u32; 4]>,
    edges: &'a mut Vec<[u32; 2]>,
) -> Option<(hinted::CheckedView<'a>, Vec<Row>, Vec<Row>, Map)> {
    write_columns::<BOTH, _>(f, rows, edges, |d, u| Some((d, u)))
}

// @ref LLP 0046.044.009#revision — keep graph construction identical.
// A declined representation cannot publish an incomplete view.
fn write_columns<'a, const BOTH: bool, T>(
    f: &FuncAnalysis,
    rows: &'a mut Vec<[u32; 4]>,
    edges: &'a mut Vec<[u32; 2]>,
    mut represent: impl FnMut(Row, Row) -> Option<(T, T)>,
) -> Option<(hinted::CheckedView<'a>, Vec<T>, Vec<T>, Map)> {
    use flow::words;
    let n = f.insts.len();
    let mut w = hinted::CheckedWriter::new(rows, n, edges)?;
    let offset = |t: Option<usize>| match t {
        Some(x) if BOTH && x >= n => None,
        Some(x) => words(x, 4),
        None => Some(u32::MAX),
    };
    let mut map = Map::new();
    for (i, inst) in f.insts.iter().enumerate() {
        map.insert(inst.pc, i);
    }
    let mut uses = Vec::with_capacity(n);
    let mut defs = Vec::with_capacity(n);
    for (i, inst) in f.insts.iter().enumerate() {
        let (u, d) = op_use_def(inst.op, f.meta.num_regs);
        let (d, u) = represent(d.words(), u.words())?;
        uses.push(u);
        defs.push(d);
        let [a, b] = op_normal_succs(inst.op, i, n, &map);
        let start = words(w.len_edges(), 2)?;
        for h in &f.handlers {
            if (h.try_start as usize) <= inst.pc
                && inst.pc < (h.try_end as usize)
                && let Some(&target) = map.get(&(h.handler_pc as usize))
            {
                if !w.reserve_edges(1) {
                    return None;
                }
                w.push_edges([offset(Some(target))?, u32::from(h.exc_reg)])
                    .ok()?;
            }
        }
        let end = words(w.len_edges(), 2)?;
        w.push_graph([offset(a)?, offset(b)?, start, end]).ok()?;
    }
    Some((w.finish()?, defs, uses, map))
}

// Reuse the exact same writer on the Rust side. Finish must succeed
// before the original buffers can enter the private prepared solver.
fn writer_rust(f: &FuncAnalysis) -> Output {
    let mut rows = Vec::with_capacity(f.insts.len());
    let mut edges = Vec::new();
    let (_, defs, uses, map) = write_graph::<false>(f, &mut rows, &mut edges).unwrap();
    let g = Graph {
        rows,
        edges,
        defs,
        uses,
    };
    let mut s = g.empty();
    let n = prepared_rust(&g, &mut s, g.budget());
    assert!((1..=g.budget()).contains(&n));
    let [x, y] = s.map(convert::<false>);
    (x, y, map)
}

fn written_rust(funcs: &[FuncAnalysis]) -> impl FnMut() + '_ {
    move || {
        for f in black_box(funcs) {
            black_box(writer_rust(f));
        }
    }
}

fn through_writer<const BOTH: bool>(f: &FuncAnalysis) -> Output {
    let n = f.insts.len();
    let mut rows = Vec::with_capacity(n);
    let mut edges = Vec::new();
    let (v, d, u, map) = write_graph::<BOTH>(f, &mut rows, &mut edges).unwrap();
    let mut x = vec![[0; 4]; n];
    let mut y = vec![[0; 4]; n];
    let limit = n as u64 * 512 + 1;
    let passes = v
        .quick(
            d.as_flattened(),
            u.as_flattened(),
            x.as_flattened_mut(),
            y.as_flattened_mut(),
            limit,
        )
        .unwrap();
    assert!((1..=limit).contains(&passes));
    (convert::<false>(x), convert::<false>(y), map)
}
fn written<const BOTH: bool>(funcs: &[FuncAnalysis]) -> impl FnMut() + '_ {
    move || {
        for f in black_box(funcs) {
            black_box(through_writer::<BOTH>(f));
        }
    }
}
fn prepared_only<const M: u8>(funcs: &[FuncAnalysis]) -> impl FnMut() + '_ {
    move || {
        for f in black_box(funcs) {
            if M == 0 {
                let mut rows = Vec::with_capacity(f.insts.len());
                let mut edges = Vec::new();
                let (v, d, u, map) = write_graph::<false>(f, &mut rows, &mut edges).unwrap();
                black_box((&v, &d, &u, &map));
            } else {
                let (g, map) = flow::prepare(&f.insts, &f.handlers, f.meta.num_regs).unwrap();
                if M == 1 {
                    let v = hinted::CheckedView::new(g.rows.as_flattened(), g.edges.as_flattened())
                        .unwrap()
                        .unwrap();
                    black_box((&v, &g.defs, &g.uses, &map));
                } else {
                    black_box((&g, &map));
                }
            }
        }
    }
}

fn attempt(rows: &[[u32; 4]], edges: &[[u32; 2]], split: usize) -> bool {
    let mut out = Vec::with_capacity(rows.len());
    let mut e = Vec::new();
    let mut w = hinted::CheckedWriter::new(&mut out, rows.len(), &mut e).unwrap();
    if !w.reserve_edges(edges.len()) {
        return false;
    }
    for &r in &rows[..split] {
        if w.push_graph(r).is_err() {
            return false;
        }
    }
    for &item in edges {
        if w.push_edges(item).is_err() {
            return false;
        }
    }
    for &r in &rows[split..] {
        if w.push_graph(r).is_err() {
            return false;
        }
    }
    w.finish().is_some()
}

fn small() {
    let none = u32::MAX;
    let mut count = 0;
    let mut check = |rows: &[[u32; 4]], edges: &[[u32; 2]]| {
        let g = rows.as_flattened();
        let e = edges.as_flattened();
        let expected = view::CheckedView::new(g, e).unwrap().is_some();
        assert_eq!(hinted::CheckedView::new(g, e).unwrap().is_some(), expected);
        for split in 0..=rows.len() {
            assert_eq!(attempt(rows, edges, split), expected, "{rows:?} {edges:?}");
            count += 1;
        }
    };
    check(&[], &[]);
    check(&[], &[[0, 0]]);
    for a in [0, 1, 4, 8, none] {
        for b in [0, 1, 4, 8, none] {
            for start in [0, 2, 4] {
                for mid in [0, 1, 2, 4, none] {
                    for end in [0, 1, 2, 4, none] {
                        let rows = [[a, b, 0, mid], [b, a, start, end]];
                        check(&rows, &[]);
                        for h in [0, 1, 4, 8, none] {
                            check(&rows, &[[h, 257]]);
                            check(&rows, &[[4, 511], [h, 3]]);
                        }
                    }
                }
            }
        }
    }
    let mut r = Vec::with_capacity(2);
    let mut e = Vec::new();
    assert!(hinted::CheckedWriter::new(&mut r, usize::MAX, &mut e).is_none());
    assert!(hinted::CheckedWriter::new(&mut r, u32::MAX as usize / 4 + 1, &mut e).is_none());
    let mut w = hinted::CheckedWriter::new(&mut r, 2, &mut e).unwrap();
    assert!(w.push_graph([4, none, 0, 0]).is_ok());
    assert!(w.finish().is_none());
    r.clear();
    let mut w = hinted::CheckedWriter::new(&mut r, 1, &mut e).unwrap();
    assert!(w.push_graph([4, none, 0, 0]).is_err());
    assert!(w.push_graph([0, none, 0, 0]).is_ok());
    assert_eq!(
        w.push_graph([0, none, 0, 0]),
        Err(hinted::WriterError::Length)
    );
    assert!(w.finish().is_some());
    eprintln!(
        "writer interleavings {count} bytes {}",
        std::mem::size_of::<hinted::CheckedWriter>()
    );
}
fn verify_write(f: &FuncAnalysis) -> usize {
    let (g, m) = flow::prepare(&f.insts, &f.handlers, f.meta.num_regs).unwrap();
    let (mut rows, mut edges) = (Vec::with_capacity(g.rows.len()), Vec::new());
    let (v, d, u, map) = write_graph::<false>(f, &mut rows, &mut edges).unwrap();
    assert_eq!((&d, &u, &map), (&g.defs, &g.uses, &m));
    let log = trace(f);
    for limit in (0..=log.len() as u64).chain([g.budget()]) {
        let mut s = g.empty();
        let [x, y] = &mut s;
        let n = v
            .quick(
                d.as_flattened(),
                u.as_flattened(),
                x.as_flattened_mut(),
                y.as_flattened_mut(),
                limit,
            )
            .unwrap();
        let mut rust = g.empty();
        assert_eq!(n, matched(&g, &mut rust, limit));
        assert_eq!(s, rust);
        if limit > 0 {
            assert_eq!(s, log[(limit as usize).min(log.len()) - 1]);
        }
    }
    assert_eq!((&rows, &edges), (&g.rows, &g.edges));
    let answer = isolated(f);
    for result in [
        through_writer::<false>(f),
        through_writer::<true>(f),
        writer_rust(f),
        fused::<false, false>(f),
        fused::<true, false>(f),
    ] {
        assert_eq!(result, answer);
    }
    for solve in [
        fast as Solve,
        borrowed,
        checked,
        matched,
        prepared_rust,
        base,
    ] {
        assert_eq!(full(f, solve, false), answer);
    }
    log.len() + 2
}

pub fn compare_writer() {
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
            .map(|i| crate::analyze::analyze_function(&m, i).unwrap())
            .collect::<Vec<_>>();
        assert_eq!(funcs.len(), [66, 47][app]);
        if action == "check" {
            calls += funcs.iter().map(verify_write).sum::<usize>();
            continue;
        }
        pairs::pair(
            &action,
            name,
            "live_write_same",
            written_rust(&funcs),
            written::<false>(&funcs),
        );
        pairs::pair(
            &action,
            name,
            "live_produce_rust",
            live(&funcs, prepared_rust, false),
            written_rust(&funcs),
        );
        for (key, left) in [
            ("scan", fast as Solve),
            ("previous", borrowed),
            ("public", checked),
            ("matched", matched),
            ("constructed", prepared_rust),
            ("base", base),
        ] {
            pairs::pair(
                &action,
                name,
                &format!("live_write_{key}"),
                live(&funcs, left, false),
                written::<false>(&funcs),
            );
        }
        pairs::pair(
            &action,
            name,
            "live_write_specialized",
            integrated::<false, false>(&funcs),
            written::<false>(&funcs),
        );
        pairs::pair(
            &action,
            name,
            "live_write_kfacts",
            integrated::<true, false>(&funcs),
            written::<false>(&funcs),
        );
        pairs::pair(
            &action,
            name,
            "live_write_original",
            original(&funcs, false),
            written::<false>(&funcs),
        );
        pairs::pair(
            &action,
            name,
            "live_write_repeat",
            written::<true>(&funcs),
            written::<false>(&funcs),
        );
        pairs::pair(
            &action,
            name,
            "live_write_noise",
            written::<false>(&funcs),
            written::<false>(&funcs),
        );
        pairs::pair(
            &action,
            name,
            "live_make_scan",
            prepared_only::<1>(&funcs),
            prepared_only::<0>(&funcs),
        );
        pairs::pair(
            &action,
            name,
            "live_make_prepared",
            prepared_only::<2>(&funcs),
            prepared_only::<0>(&funcs),
        );
        pairs::pair(
            &action,
            name,
            "live_make_noise",
            prepared_only::<0>(&funcs),
            prepared_only::<0>(&funcs),
        );
    }
    if action == "check" {
        assert_eq!(calls, 475);
    }
}
