pub fn exports(source: &str) -> Result<String, String> {
    let limit = || "image export resource limit".to_owned();
    let upper = (source.len() as u64).saturating_mul(2).saturating_add(128);
    if !crate::k::aim_span(upper).unwrap() {
        return wide(source, 1 << 20);
    }
    let initial = (source.len() * 2 + 128).min(u32::MAX as usize);
    let mut dst = Vec::new();
    dst.try_reserve_exact(initial).map_err(|_| limit())?;
    dst.resize(initial, 0);
    loop {
        let code = crate::k::aim_exports(source.as_bytes(), &mut dst).unwrap();
        if code >> 32 > 1 {
            return wide(source, 1 << 20);
        }
        let size = usize::try_from(code & u64::from(u32::MAX)).map_err(|_| limit())?;
        if size > dst.len() {
            dst.try_reserve_exact(size - dst.len())
                .map_err(|_| limit())?;
            dst.resize(size, 0);
            continue;
        }
        dst.truncate(size);
        let s = String::from_utf8(dst).unwrap();
        return if code >> 32 == 0 { Ok(s) } else { Err(s) };
    }
}

// The K scanner owns the cursors and index. The host lends each requested
// window and copies the publication spans into the caller's String.
pub(crate) fn wide(source: &str, width: usize) -> Result<String, String> {
    use crate::k;
    assert!((31..u32::MAX as usize).contains(&width));
    let mut text = Vec::with_capacity(source.len() + 1);
    let mut scratch = vec![0; width.min(source.len()) + 1];
    let mut state = [0; 3];
    let mut input = source.as_bytes();
    while !input.is_empty() {
        let piece = &input[..input.len().min(width)];
        assert!(k::aim_normalize(&mut state, piece, input.len() > width, &mut scratch).unwrap());
        text.extend_from_slice(&scratch[..state[1] as usize]);
        input = &input[state[0] as usize..];
    }
    let mut output = Vec::new();
    let mut heads = vec![0; k::aim_wide_slots(text.len() as u64).unwrap() as usize];
    let mut rows = vec![[0u64; 3]];
    let mut s = [0u64; 16];
    let mut label = [0; 96];
    let window = |start: u64, end: u64| {
        let rest = &text[start as usize..end as usize];
        &rest[..rest.len().min(width)]
    };
    loop {
        let piece = window(s[0], text.len() as u64);
        let more = text.len() - s[0] as usize > width;
        let mut op = k::aim_scan(&mut s, piece, more, &heads).unwrap();
        if op == 0 {
            continue;
        }
        while op == 1 {
            let row = &rows[s[8] as usize];
            let a = window(s[3] + s[9], s[4]);
            let b = window(row[0] + s[9], row[1]);
            op = k::aim_candidate(&mut s, row, a, b).unwrap();
        }
        let tag =
            k::aim_finish_export(&mut s, op, rows.len() as u64, &mut heads, &mut label).unwrap();
        match tag {
            6 => output.clear(),
            7 | 8 => output.extend_from_slice(&text[s[10] as usize..s[11] as usize]),
            _ => panic!("invalid K export request"),
        }
        if tag == 8 {
            return Ok(String::from_utf8(output).unwrap());
        }
        output.extend_from_slice(&label[..s[12] as usize]);
        output.extend_from_slice(&text[s[13] as usize..s[14] as usize]);
        output.extend_from_slice(&label[s[12] as usize..s[15] as usize]);
        if tag == 6 {
            return Err(String::from_utf8(output).unwrap());
        }
        rows.push([s[9], s[14], s[8]]);
    }
}
