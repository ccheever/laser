// Project Plan and mode facts without interpreting code in the adapter.
struct Loan {
    words: Vec<u32>,
    bytes: Vec<u8>,
}
impl Loan {
    fn new(p: &Plan, read: bool) -> Self {
        let wp = WebPlan::new(p);
        let mut bytes = p.code.to_vec();
        let mut w = vec![
            ix(p.strings.len()),
            ix(bytes.len()),
            ix(p.bindings.len()),
            ix(p.nodes.len()),
            ix(p.theme.len()),
            ix(p.theme_slices.len()),
            ix(p.axes.len()),
            ix(p.looks.len()),
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        ];
        for s in p.strings.iter() {
            w.extend([
                ix(bytes.len()),
                ix(s.len()),
                exact_kernel_style::style::BoxShadows::check(s).is_ok() as u32,
            ]);
            bytes.extend(s.as_bytes());
        }
        w[8] = ix(w.len());
        let mut names = vec![];
        let base = w.len()
            + 8 * p.bindings.len()
            + 2 * p.nodes.len()
            + 6 * p.theme.len()
            + p.theme_slices.len();
        for row in p.bindings.iter() {
            let admits = StyleId::from_bit(row.id.into())
                .map_or(2, |id| theme::admits(Kind::Color, id) as u32);
            let start = ix(base + names.len());
            let mut count = 0;
            if read && row.kind == exact_plan::BindingKind::Style {
                if let Some(val) = value(p, row.expr) {
                    match crate::mode::read(&wp, &row, &val, 0) {
                        Ok((_, refs)) => {
                            count = ix(refs.len());
                            for name in refs {
                                names.extend([ix(bytes.len()), ix(name.len())]);
                                bytes.extend(name.as_bytes());
                            }
                        }
                        Err(_) => count = u32::MAX,
                    }
                }
            }
            w.extend([
                row.kind as u32,
                row.id.into(),
                row.written as u32,
                row.expr.offset,
                row.expr.len,
                admits,
                start,
                count,
            ]);
        }
        w[9] = ix(w.len());
        for node in p.nodes.iter() {
            w.extend([node.bindings.start, node.bindings.len]);
        }
        w[10] = ix(w.len());
        for t in &p.theme {
            w.extend([
                t.name.0,
                t.role.0,
                t.value.0,
                t.kind.into(),
                t.slices.start,
                t.slices.len,
            ]);
        }
        w[11] = ix(w.len());
        for t in &p.theme_slices {
            w.push(t.value.0);
        }
        w.extend(names);
        w[12] = ix(w.len());
        for l in &p.looks {
            w.extend(l.bindings.iter().map(|b| b.0));
        }
        w[13] = ix(w.len());
        p.each_code(&mut |c| w.extend([c.offset, c.len]));
        w[14] = ix(w.len());
        Self { words: w, bytes }
    }
}
