// Generated differential driver only. Keep the pre-batch ABI comparisons.
fn column_pairs(kind: forma::Kind, values: &[String]) -> Vec<(&'static str, String)> {
    let mut pairs = Vec::new();
    for v in values {
        let columns = by_column(kind, v);
        pairs.push((if columns.is_some() { "+" } else { "" }, v.clone()));
        pairs.extend(columns.into_iter().flatten());
    }
    pairs
}

fn raw_expanded(kind: forma::Kind, values: &[String]) -> Vec<String> {
    let pairs = column_pairs(kind, values);
    let table = cl_ffi::pairs(pairs.iter().map(|(k, v)| (*k, v.as_str())));
    let mut rows = vec![0; pairs.len() * 2];
    let n = cl_ffi::cl_scale_expanded(&table, &mut rows).unwrap();
    rows[..2 * n as usize]
        .chunks_exact(2)
        .map(|r| String::from_utf8(table[r[0] as usize..r[1] as usize].to_vec()).unwrap())
        .collect()
}

fn raw_place(kind: forma::Kind, values: &[String], px_text: &str) -> Option<String> {
    let pairs = column_pairs(kind, values);
    let table = cl_ffi::pairs(pairs.iter().map(|(k, v)| (*k, v.as_str())));
    let mut dst = vec![0; table.len() + 16];
    let n = cl_ffi::cl_scale_place(&table, px_text.as_bytes(), &mut dst).unwrap();
    (n != 0).then(|| cl_ffi::string(dst, n))
}

fn raw_refusal(kind: forma::Kind, name: &str, v: &str) -> Option<(&'static str, String)> {
    let tag = match kind {
        forma::Kind::Length => 1,
        forma::Kind::BoxShadow => 2,
        forma::Kind::TextShadow => 3,
        _ => return None,
    };
    let (column, text, reason, status) = if tag == 1 {
        (unfolded(v)?, String::new(), String::new(), 1)
    } else {
        let mut columns = shadow_columns(v)?;
        let mut errors = Vec::new();
        let mut statuses = Vec::new();
        for (_, text) in &columns {
            let error = text.as_deref().and_then(|s| shadow_error(tag, s));
            statuses.push(match (text, &error) {
                (None, _) => 1,
                (_, Some(_)) => 2,
                _ => 0,
            });
            errors.push(error);
        }
        let i = first_failed(&statuses)?;
        (
            columns[i].0,
            columns[i].1.take().unwrap_or_default(),
            errors[i].take().unwrap_or_default(),
            statuses[i] as u32,
        )
    };
    let mut dst = vec![0; 256 + name.len() + v.len() + column.len() + text.len() + reason.len()];
    let n = cl_ffi::cl_scale_refusal(
        tag,
        name.as_bytes(),
        v.as_bytes(),
        column.as_bytes(),
        text.as_bytes(),
        reason.as_bytes(),
        status,
        &mut dst,
    )
    .unwrap();
    Some((
        if tag == 1 {
            "forma-kind"
        } else {
            "forma-base-expression"
        },
        cl_ffi::string(dst, n),
    ))
}
