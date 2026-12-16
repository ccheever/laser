// Each call lends complete UTF-8 scalars. Keep the presence column on
// every pass, including empty fields. K still selects the winning row,
// test-id fallback and href, and copies every published byte.
fn origin_catalog(
    raw: &[k::CeOriginEntry],
    values: &[Option<String>],
    capacity: u32,
) -> (Vec<k::CeOriginEntry>, Vec<Option<String>>) {
    let mut rows = vec![k::CeOriginEntry::default(); raw.len()];
    let mut order = vec![0; raw.len()];
    let mut labels = vec![k::CeOriginText::default(); raw.len() * 8];
    let mut result = vec![None; labels.len()];
    let mut offsets = vec![0; values.len()];
    let mut bytes = Vec::new();
    let mut fields = Vec::with_capacity(values.len());
    assert!(capacity >= 4);
    loop {
        fields.clear();
        bytes.clear();
        let mut more = false;
        for (value, offset) in values.iter().zip(&mut offsets) {
            let tail = &value.as_deref().unwrap_or_default()[*offset..];
            let end = tail.floor_char_boundary(capacity as usize - bytes.len());
            fields.push(k::CeOriginText {
                first: bytes.len() as u32,
                count: end as u32,
                present: value.is_some() as u8,
            });
            bytes.extend_from_slice(&tail.as_bytes()[..end]);
            *offset += end;
            more |= end < tail.len();
        }
        let mut text = vec![0; bytes.len()];
        let n = k::ce_origin_catalog(raw, &fields, &bytes, &mut order, &mut rows, &mut labels, &mut text)
            .unwrap();
        let n = u32::try_from(n).expect("invalid companion source") as usize;
        for (span, value) in labels[..n * 8].iter().zip(&mut result) {
            if span.present != 0 {
                let lo = span.first as usize;
                let part = &text[lo..lo + span.count as usize];
                value.get_or_insert_with(String::new).push_str(core::str::from_utf8(part).unwrap());
            }
        }
        if !more {
            rows.truncate(n);
            return (rows, result);
        }
    }
}

// Use overlapping windows for oversized role tokens. A non-space guard
// on each artificial edge prevents an embedded "log" from looking whole.
// The overlap contains the three bytes and both token boundaries.
fn origin_keyword(value: &str, capacity: u32) -> u32 {
    let limit = capacity as usize;
    if value.len() <= limit {
        return k::ce_origin_keyword(value.as_bytes()).unwrap();
    }
    assert!(limit >= 24);
    let mut start = 0;
    loop {
        let end = value.floor_char_boundary(start + limit - 2);
        let mut part = Vec::new();
        if start != 0 {
            part.push(0);
        }
        part.extend_from_slice(&value.as_bytes()[start..end]);
        if end != value.len() {
            part.push(0);
        }
        let class = k::ce_origin_keyword(&part).unwrap();
        if class != 0 || end == value.len() {
            return class;
        }
        start = value.floor_char_boundary(end - 5);
    }
}
