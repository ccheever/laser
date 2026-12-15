fn derive_cases(out: &mut std::fs::File) {
    use std::io::Write;
    let s = Span::point(1, 1);
    let id = |i: usize| Expr::Ident(format!("d{i}"), s);
    let prop = || Expr::Ident("p".into(), s);
    for n in [0, 1, 2, 3, 7, 14, 15, 16, 21] {
        for mode in 0..6 {
            let mut input = contract_syntax::parse(
                "component App\n  props\n    p: number\n  view\n    text d0\n",
            )
            .unwrap();
            let c = &mut input.components[0];
            for i in 0..n {
                let next = if i + 1 < n { id(i + 1) } else { prop() };
                let expr = match mode {
                    0 => next,
                    1 => id((i + 1) % n),
                    2 => Expr::Call("p".into(), vec![id(i)], s),
                    3 => Expr::Ternary(Box::new(next), Box::new(id(n - 1)), Box::new(id(1)), s),
                    4 => Expr::Let {
                        name: format!("d{}", i + 1),
                        value: Box::new(prop()),
                        body: Box::new(next),
                        span: s,
                    },
                    _ => Expr::Str("unused".into(), s),
                };
                c.derives.push(contract_syntax::Binding {
                    name: format!("d{i}"),
                    expr,
                    span: s,
                });
            }
            let (names, flags, defs, refs, binds) = derive_rows(c, &BTreeSet::from(["d0"]));
            let (read, order) = component_reads(c);
            let mut want = vec![derive_depth(c) as u32, order.len() as u32];
            want.extend(names.iter().map(|n| u32::from(read.contains(n))));
            want.extend(order.iter().map(|&i| i as u32));
            writeln!(
                out,
                "derive\t{}\t{}\t{}\t{}\t{}",
                words(&flags),
                words(&defs),
                words(&refs),
                words(&binds),
                words(&want)
            )
            .unwrap();
        }
    }
}
