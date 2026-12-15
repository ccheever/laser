pub fn scan(text: &str) -> Vec<Cite> {
    let mut out = vec![0; text.len()];
    let n = crate::host::gv_scan(text.as_bytes(), &mut out).unwrap();
    out[..n as usize]
        .chunks_exact(3)
        .map(|row| {
            let [start, end, after] = [row[0] as usize, row[1] as usize, row[2] as usize];
            Cite {
                number: text[start..end].into(),
                section: (end < after).then(|| text[end + 1..after].into()),
                start,
                end,
            }
        })
        .collect()
}
