use crate::ffi;
pub(super) fn presentation<'a>(
    name: &str,
    value: &'a str,
    weight: u16,
) -> std::borrow::Cow<'a, str> {
    let mut dst = vec![0; value.len().max(512)];
    let n =
        ffi::svg_presentation(name.as_bytes(), value.as_bytes(), weight.into(), &mut dst).unwrap();
    assert!(n <= dst.len() as u64);
    dst.truncate(n as usize);
    std::borrow::Cow::Owned(String::from_utf8(dst).unwrap())
}
pub(super) fn families(s: &str) -> Option<Vec<(bool, String)>> {
    let mut rows = [0; 192];
    let mut dst = vec![0; s.len() * 3 + 1];
    let n = ffi::svg_families(s.as_bytes(), &mut dst, &mut rows).unwrap();
    if n == 0 {
        return None;
    }
    Some(
        rows[..n as usize]
            .chunks_exact(3)
            .map(|r| {
                (
                    r[0] == 1,
                    std::str::from_utf8(&dst[r[1] as usize..r[2] as usize])
                        .unwrap()
                        .to_owned(),
                )
            })
            .collect(),
    )
}
