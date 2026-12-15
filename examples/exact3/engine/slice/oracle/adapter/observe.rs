use super::{Asked, k};
fn field(buf: &mut Vec<u8>, s: Option<&str>) {
    if let Some(s) = s {
        buf.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
        buf.extend(s.as_bytes());
    } else {
        buf.extend(u32::MAX.to_le_bytes());
    }
}
pub fn list(v: &[String]) -> Vec<u8> {
    let mut b = vec![];
    for s in v {
        field(&mut b, Some(s));
    }
    b
}
pub fn pairs<'a>(xs: impl IntoIterator<Item = (&'a String, &'a String)>) -> Vec<u8> {
    let mut b = vec![];
    for (k, v) in xs {
        field(&mut b, Some(k));
        field(&mut b, Some(v));
    }
    b
}
pub fn sources<'a>(items: impl IntoIterator<Item = Option<&'a str>>) -> Vec<u8> {
    let mut b = vec![];
    for item in items {
        field(&mut b, item);
    }
    b
}
pub fn work(xs: &[Asked]) -> Vec<u8> {
    let mut b = vec![];
    for w in xs {
        for s in [&w.label, &w.method, &w.url] {
            field(&mut b, Some(s));
        }
        b.push(w.forced as u8);
        field(&mut b, w.body.as_deref());
        b.push(w.turn.is_some() as u8);
        if let Some(n) = w.turn {
            b.extend(n.to_le_bytes());
        }
    }
    b
}
pub fn sort(xs: &mut Vec<String>) {
    let src = list(xs);
    let mut offsets = vec![0; xs.len()];
    let mut dst = vec![0; src.len()];
    let n = k::slice_sorted(&src, &mut offsets, &mut dst).unwrap();
    assert_eq!(n, src.len() as i64);
    let mut p = 0;
    for s in xs {
        let n = u32::from_le_bytes(dst[p..p + 4].try_into().unwrap()) as usize;
        p += 4;
        *s = String::from_utf8(dst[p..p + n].into()).unwrap();
        p += n;
    }
}
pub fn same(a: &[u8], b: &[u8]) -> bool {
    k::slice_observed(a, b, false).unwrap()
}
