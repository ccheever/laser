// Marshal the ordered property slice. Only K formats values and chooses
// byte ranges. A failed attempt publishes no strings.
fn fields_carried(set: &dyn exact_core::scene_delta::columns::Set) -> Vec<(u16, String)> {
    use exact_core::scene_delta::columns::Value;
    let mut rows = Vec::new();
    let mut text = Vec::new();
    for (id, value) in set.rows() {
        let (tag, bits) = match value {
            Value::Str(s) => {
                let start = u32::try_from(text.len()).unwrap();
                let word = s.try_string().unwrap_or_default();
                text.extend_from_slice(word.as_bytes());
                (
                    0,
                    (u64::from(start) << 32) | u64::from(u32::try_from(word.len()).unwrap()),
                )
            }
            Value::Bool(b) => (1, u64::from(*b)),
            Value::Int(n) => (2, *n as u64),
            Value::Float(bits) => (3, *bits),
        };
        rows.extend([u64::from(*id), tag, bits]);
    }
    let mut shown = vec![0; rows.len()];
    let mut dst = vec![0; text.len() + 32 * set.rows().len()];
    loop {
        let n = fields_bindings::ce_carried(&rows, &text, &mut shown, &mut dst).unwrap();
        if n >= 0 {
            break;
        }
        assert_eq!(n, -1);
        dst.resize(2 * dst.len(), 0);
    }
    shown
        .chunks_exact(3)
        .map(|r| {
            let bytes = &dst[r[1] as usize..(r[1] + r[2]) as usize];
            (r[0] as u16, String::from_utf8(bytes.to_vec()).unwrap())
        })
        .collect()
}
