// Identity table for this checked generation. Role keys share an ID
// across spellings. Exact spelling IDs remain separate.
use super::{forma, role_named};
use std::collections::BTreeMap;

pub(super) fn scheme_rows(f: &forma::Folding) -> (u32, Vec<u32>, Vec<u64>) {
    let mut ids = BTreeMap::new();
    let mut intern = |s: &str, role: bool| {
        let key = if role {
            role_named(s)
                .map(|(id, _)| Ok(id))
                .unwrap_or_else(|| Err(s.to_owned()))
        } else {
            Err(s.to_owned())
        };
        let n = u32::try_from(ids.len()).unwrap();
        *ids.entry(key).or_insert(n)
    };
    let mut data = Vec::new();
    let mut values = Vec::new();
    for (t, d) in f.tokens.iter().zip(&f.design.tokens) {
        for v in &t.values {
            values.push(match v {
                forma::Value::Color(forma::Folded::One(h)) => h.wide().alpha.to_bits(),
                _ => u64::MAX,
            });
        }
        data.extend([
            intern(&d.name.value, false),
            intern(&t.name, false),
            intern(&d.name.value, true),
            intern(&t.name, true),
            intern(d.value.value.trim(), true),
            u32::from(!d.whens.is_empty()),
            u32::from(t.fixed),
            u32::try_from(values.len()).unwrap(),
        ]);
    }
    (ids.len() as u32, data, values)
}

use super::Expr;
pub(super) fn leaf_rows<'a>(expr: &'a Expr) -> (Vec<u32>, Vec<&'a Expr>) {
    fn visit<'a>(
        e: &'a Expr,
        ids: &mut Vec<&'a str>,
        nodes: &mut Vec<u32>,
        items: &mut Vec<&'a Expr>,
    ) -> u32 {
        let mut key = |k: &'a str| {
            let next = ids.len() as u32;
            ids.push(k);
            next
        };
        let row = match e {
            Expr::Ternary(_, a, b, _)
            | Expr::Match {
                some: a, none: b, ..
            } => [
                1,
                0,
                visit(a, ids, nodes, items),
                visit(b, ids, nodes, items),
            ],
            Expr::Let {
                name, value, body, ..
            } => [
                2,
                key(name),
                visit(value, ids, nodes, items),
                visit(body, ids, nodes, items),
            ],
            Expr::Ident(name, _) => [3, key(name), 0, 0],
            Expr::Str(..) => [0, 1, 0, 0],
            Expr::Number(..) => [0, 2, 0, 0],
            Expr::Template(..) => [0, 3, 0, 0],
            _ => [0, 0, 0, 0],
        };
        nodes.extend(row);
        items.push(e);
        (items.len() - 1) as u32
    }
    let mut nodes = vec![];
    let mut items = vec![];
    let mut spellings = Vec::new();
    visit(expr, &mut spellings, &mut nodes, &mut items);
    let (ids, _) = keys(spellings.into_iter().map(|s| (s, 0)));
    for row in nodes.chunks_exact_mut(4) {
        if matches!(row[0], 2 | 3) {
            row[1] = ids[row[1] as usize];
        }
    }
    (nodes, items)
}

pub(super) fn css_ids(values: &[String], profile: Option<&str>) -> (Vec<u32>, u32, Vec<String>) {
    let all: Vec<_> = values.iter().map(String::as_str).chain(profile).collect();
    let (mut ids, first) = keys(all.iter().map(|&s| (s, 0)));
    let replacement = if profile.is_some() {
        ids.pop().unwrap()
    } else {
        u32::MAX
    };
    (
        ids,
        replacement,
        first.into_iter().map(|i| all[i].to_owned()).collect(),
    )
}

pub(super) fn profile_rows(d: &forma::Design) -> (u32, Vec<u32>, Vec<u8>) {
    let (ids, first) = keys(
        d.tokens
            .iter()
            .flat_map(|t| [(t.name.value.as_str(), 1), (t.value.value.trim(), 1)]),
    );
    let mut rows = Vec::new();
    let mut data = Vec::new();
    for (t, id) in d.tokens.iter().zip(ids.chunks_exact(2)) {
        let text = t.value.value.trim();
        rows.extend([
            id[0],
            id[1],
            u32::from(forma::within_bounds(&t.value.value)),
            t.whens.len() as u32,
            u32::from(super::parses(text)),
        ]);
        data.extend(u32::try_from(text.len()).unwrap().to_le_bytes());
        data.extend(text.as_bytes());
    }
    (first.len() as u32, rows, data)
}

pub(super) fn mentions(d: &forma::Design, active: &[u32]) -> Vec<u32> {
    let mut pool = Vec::new();
    let mut ends = Vec::new();
    let mut limits = Vec::new();
    for t in &d.tokens {
        pool.extend(t.name.value.as_bytes());
        ends.push(u32::try_from(pool.len()).unwrap());
    }
    for t in &d.tokens {
        for v in std::iter::once(&t.value).chain(t.whens.iter().map(|w| &w.value)) {
            pool.extend(v.value.as_bytes());
            ends.push(u32::try_from(pool.len()).unwrap());
        }
        limits.push(u32::try_from(ends.len()).unwrap());
    }
    let mut bad = vec![0; d.tokens.len()];
    let n = crate::ffi::cl_theme_profile_mentions(
        &pool,
        &ends,
        &limits,
        active,
        &mut vec![0; active.len() * 8],
        &mut vec![0; pool.len() + 1],
        &mut bad,
    )
    .unwrap();
    assert_ne!(n, u32::MAX);
    bad.truncate(n as usize);
    bad
}

pub(super) fn pack_axes(axes: &[(String, Vec<String>)]) -> Vec<u8> {
    fn put(buf: &mut Vec<u8>, s: &str) {
        buf.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
        buf.extend(s.as_bytes());
    }
    let mut buf = Vec::new();
    for (name, values) in axes {
        put(&mut buf, name);
        buf.extend(u32::try_from(values.len()).unwrap().to_le_bytes());
        for value in values {
            put(&mut buf, value);
        }
    }
    buf
}
pub(super) fn keys<'a>(values: impl IntoIterator<Item = (&'a str, u8)>) -> (Vec<u32>, Vec<usize>) {
    let mut pool = Vec::new();
    let mut ends = Vec::new();
    let mut modes = Vec::new();
    for (s, mode) in values {
        pool.extend_from_slice(s.as_bytes());
        ends.push(u32::try_from(pool.len()).unwrap());
        modes.push(mode);
    }
    let mut ids = vec![0; ends.len()];
    let mut first = vec![0; ends.len()];
    let n = crate::ffi::cl_theme_keys(
        &pool,
        &ends,
        &modes,
        &mut vec![0; 8 * ends.len()],
        &mut ids,
        &mut first,
    )
    .unwrap();
    assert_ne!(n, u32::MAX);
    (
        ids,
        first[..n as usize].iter().map(|&k| k as usize).collect(),
    )
}
