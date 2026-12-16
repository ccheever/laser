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

fn measure_length_in(text: &str, table: &theme::Table, column: u32, depth: u8) -> Option<Box<str>> {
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
    let cell = collection_cell(text, column);
    let result = k::cl_col_measure(
        text.as_bytes(),
        &names,
        &rows,
        depth.into(),
        true,
        cell.is_some(),
    )
    .unwrap();
    let entry = match result as u32 {
        0 => return None,
        2 => return cell,
        3 => &table[(result >> 32) as usize],
        _ => unreachable!(),
    };
    let alias = entry.value.trim();
    let base = collection_cell(alias, column);
    match k::cl_col_alias(
        alias.as_bytes(),
        entry.name.as_bytes(),
        base.is_some(),
        depth.into(),
    )
    .unwrap()
    {
        0 => {}
        1 => return measure_length_in(alias, table, column, depth + 1),
        2 => return base,
        3 => {
            let mut rest = alias;
            let mut substituted = String::new();
            while let Some((before, word, after)) = collection_token(rest, column) {
                substituted.push_str(before);
                let value = measure_length_in(word, table, column, depth + 1)?;
                let trimmed = value.trim();
                let group = k::cl_col_group(trimmed.as_bytes()).unwrap();
                if group {
                    substituted.push('(');
                }
                substituted.push_str(trimmed);
                if group {
                    substituted.push(')');
                }
                rest = after;
            }
            if rest.len() != alias.len() {
                substituted.push_str(rest);
                let px = collection_fold(&substituted, column, true)?;
                return Some(format!("{}px", exact_num::Shortest32(px)).into());
            }
        }
        _ => unreachable!(),
    }
    Some(entry.value.clone())
}

fn collection_cell(text: &str, column: u32) -> Option<Box<str>> {
    let mut n = [0.0];
    let unit = match k::cl_col_scale(text.as_bytes(), column, &mut n).unwrap() {
        0 => return None,
        1 => "px",
        2 => "ch",
        _ => unreachable!(),
    };
    Some(format!("{}{unit}", exact_num::Shortest(n[0])).into())
}

fn collection_token(text: &str, column: u32) -> Option<(&str, &str, &str)> {
    let range = k::cl_col_token(text.as_bytes(), column).unwrap();
    let start = range as u32 as usize;
    let end = (range >> 32) as usize;
    (range != 0).then(|| (&text[..start], &text[start..end], &text[end..]))
}

fn collection_fold(text: &str, column: u32, substituted: bool) -> Option<f32> {
    let word = k::cl_col_fold(text.as_bytes(), column, substituted).unwrap();
    (word != 0).then(|| f32::from_bits(word as u32))
}

fn collection_column(column: u32, terminal: bool, name: &mut [u8; 8]) -> Option<&str> {
    let n = k::cl_col_column(column, terminal, name).unwrap() as usize;
    (n != 0).then(|| std::str::from_utf8(&name[..n]).unwrap())
}

fn collection_style(value: &StyleValue) -> Option<f32> {
    let (tag, bits, text, x, y) = match value {
        StyleValue::Number(n) => (0, n.to_bits(), "", 0, 0),
        StyleValue::Text(s) => (1, 0, s.as_ref(), 0, 0),
        StyleValue::Percent(n) => (2, n.to_bits(), "", 0, 0),
        StyleValue::Auto => (3, 0, "", 0, 0),
        StyleValue::Vec2(x, y) => (4, 0, "", x.to_bits(), y.to_bits()),
    };
    let word =
        k::cl_col_style(StyleId::MarginTop as u32, tag, bits, text.as_bytes(), x, y).unwrap();
    (word != 0).then(|| f32::from_bits(word as u32))
}

fn window_margin(value: &StyleValue) -> Result<WindowMargin, &'static str> {
    // Preserve the full authored f64 until after the sign check. Converting
    // negative subnormals to f32 here would turn them into accepted zeros.
    let (kind, n) = if let StyleValue::Number(n) = value {
        (0, *n)
    } else if let Some(px) = collection_style(value) {
        (0, f64::from(px))
    } else {
        let row = StyleId::MarginTop;
        let mut style = StyleProps::default();
        let (set, _) = theme::recorded(|| style.set_dynamic(row, value));
        if set.is_err() {
            (3, 0.0)
        } else {
            let margin = point_margin(style.margin_top.clone());
            match (margin, style.relative.get(row)) {
                (_, Some((relative::Unit::Hairline, n))) => {
                    debug_assert!(n == 1.0);
                    (1, f64::from(n))
                }
                (Dimension::Points(n), None) => (0, f64::from(n)),
                _ => (2, 0.0),
            }
        }
    };
    match k::cl_col_margin(kind, n.to_bits()).unwrap() {
        0 if kind == 1 => Ok(WindowMargin::Hairline),
        0 => Ok(WindowMargin::Points(n as f32)),
        1 => Err("is negative"),
        2 => Err("is outside the range of layout lengths"),
        3 => Err("does not resolve to a length"),
        4 => Err("depends on layout"),
        _ => unreachable!(),
    }
}
