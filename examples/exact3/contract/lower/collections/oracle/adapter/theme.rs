fn point_margin(d: Dimension) -> Dimension {
    let val = |node: &calc::Node| match node {
        calc::Node::Value(x, u) => (
            match u {
                calc::Unit::Px => 1,
                calc::Unit::Percent => 2,
                _ => 0,
            },
            x.to_bits(),
        ),
        _ => (0, 0),
    };
    let bits = match &d {
        Dimension::Calc(p, x) => {
            k::cl_col_normalize(true, 2, 1, f64::from(*p).to_bits(), f64::from(*x).to_bits())
        }
        Dimension::Compare(c) => match c.node() {
            Some(calc::Node::Sum(terms)) => match terms.as_slice() {
                [a, b] => {
                    let (l, x) = val(a);
                    let (r, y) = val(b);
                    k::cl_col_normalize(false, l, r, x, y)
                }
                _ => return d,
            },
            _ => return d,
        },
        _ => return d,
    }
    .unwrap();
    if bits == 0 {
        d
    } else {
        Dimension::Points(f32::from_bits(bits as u32))
    }
}

fn measure_length_in(
    text: &str,
    table: &theme::Table,
    column: Column,
    depth: u8,
) -> Option<Box<str>> {
    let text = text.trim();
    if k::cl_col_measure(text.as_bytes(), &[], &[], depth.into(), false, false).unwrap() == 1 {
        if let Some(expr) = theme::math_with(text, |word| {
            measure_length_in(word, table, column, depth + 1).map(String::from)
        }) {
            return Some(expr.into());
        }
    }
    let mut names = vec![];
    let mut rows = vec![];
    for e in table.iter() {
        names.extend_from_slice(e.name.as_bytes());
        rows.extend([
            u32::try_from(names.len()).unwrap(),
            u32::from(e.kind == theme::Kind::Length),
        ]);
    }
    let result = k::cl_col_measure(
        text.as_bytes(),
        &names,
        &rows,
        depth.into(),
        true,
        scale::is_base(text),
    )
    .unwrap();
    let entry = match result as u32 {
        0 => return None,
        2 => return Some(scale::css(scale::of(text, column)?).into()),
        3 => &table[(result >> 32) as usize],
        _ => unreachable!(),
    };
    let alias = entry.value.trim();
    match k::cl_col_alias(
        alias.as_bytes(),
        entry.name.as_bytes(),
        scale::is_base(alias),
        depth.into(),
    )
    .unwrap()
    {
        0 => {}
        1 => return measure_length_in(alias, table, column, depth + 1),
        2 => return Some(scale::css(scale::of(alias, column)?).into()),
        3 => {
            if !scale::named_in(alias).is_empty() {
                let substituted = scale::substitute_with(alias, |base| {
                    measure_length_in(base, table, column, depth + 1).map(String::from)
                })?;
                let px = scale::fold(&substituted)?;
                return Some(format!("{}px", exact_num::Shortest32(px)).into());
            }
        }
        _ => unreachable!(),
    }
    Some(entry.value.clone())
}
