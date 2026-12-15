pub(crate) fn values(cx: &LowerCx, text: &str) -> Option<Vec<String>> {
    let mut scratch = [0; 64];
    if cl_ffi::cl_scale_values(text.as_bytes(), &[], &mut scratch).unwrap() == 0 {
        return None;
    }
    let data = cl_ffi::pairs(cx.scale_declared.iter().map(|s| (s.as_str(), "")));
    let mut dst = vec![0; 64];
    let n = cl_ffi::cl_scale_values(text.as_bytes(), &data, &mut dst).unwrap();
    (n != 0).then(|| {
        cl_ffi::string(dst, n)
            .split('|')
            .map(str::to_string)
            .collect()
    })
}
pub(crate) fn sizes() -> impl Iterator<Item = (String, String)> {
    (0..).map_while(|index| {
        let mut dst = vec![0; 64];
        let n = cl_ffi::cl_scale_sizes(index, &mut dst).unwrap();
        (n != 0).then(|| {
            let entry = cl_ffi::string(dst, n);
            let (k, v) = entry.split_once('=').unwrap();
            (k.to_string(), v.to_string())
        })
    })
}
pub(crate) fn px(n: f32) -> String {
    let mut dst = vec![0; 64];
    let size = cl_ffi::cl_scale_px(n.to_bits(), &mut dst).unwrap();
    cl_ffi::string(dst, size)
}

pub(crate) fn expanded(kind: forma::Kind, values: &[String]) -> Vec<String> {
    let pairs = column_pairs(kind, values);
    let table = cl_ffi::pairs(pairs.iter().map(|(k, v)| (*k, v.as_str())));
    let mut rows = vec![0; pairs.len() * 2];
    let n = cl_ffi::cl_scale_expanded(&table, &mut rows).unwrap();
    rows[..2 * n as usize]
        .chunks_exact(2)
        .map(|r| String::from_utf8(table[r[0] as usize..r[1] as usize].to_vec()).unwrap())
        .collect()
}

pub(crate) fn place(kind: forma::Kind, values: &[String], px_text: &str) -> Option<String> {
    let pairs = column_pairs(kind, values);
    let table = cl_ffi::pairs(pairs.iter().map(|(k, v)| (*k, v.as_str())));
    let mut dst = vec![0; table.len() + 16];
    let n = cl_ffi::cl_scale_place(&table, px_text.as_bytes(), &mut dst).unwrap();
    (n != 0).then(|| cl_ffi::string(dst, n))
}

pub(crate) fn columns(value: &str) -> Option<Vec<(&'static str, f32)>> {
    evaluate_all(value, 0)
}
pub(crate) fn ranged(value: &str) -> Option<Vec<(&'static str, f32)>> {
    evaluate_all(value, 1)
}
pub(crate) fn unfolded(value: &str) -> Option<&'static str> {
    let expr = request(value, 0)?;
    let results = scale::COLUMNS.map(|(_, c)| scale::evaluate(&expr, c).is_none() as u8);
    Some(scale::COLUMNS[first_failed(&results)?].0)
}
pub(crate) fn shadow_columns(value: &str) -> Option<Vec<(&'static str, Option<String>)>> {
    let expr = request(value, 2)?;
    Some(
        scale::COLUMNS
            .iter()
            .map(|(n, c)| {
                (
                    *n,
                    scale::fold_lengths(&expr, |name| scale::of(name, *c).map(scale::css)),
                )
            })
            .collect(),
    )
}
pub(crate) fn refusal(kind: forma::Kind, name: &str, v: &str) -> Option<(&'static str, String)> {
    use exact_kernel_style::style::{BoxShadows, TextShadow};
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
            let error = text.as_ref().and_then(|s| match tag {
                2 => BoxShadows::check(s).err().map(|e| e.to_string()),
                _ => TextShadow::check(s).err().map(|e| e.to_string()),
            });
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
