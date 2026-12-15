use port_canvas::ffi;
/// Read the list headers and borrow the validated operand spans.
pub fn records(bytes: &[u8]) -> Result<Vec<Record<'_>>, Malformed> {
    let mut offsets = vec![0; bytes.len() / 8];
    let mut message = [0; 768];
    let mut meta = [0; 2];
    let result = ffi::canvas_index(
        bytes,
        false,
        &mut [],
        0,
        &mut offsets,
        &mut message,
        &mut meta,
    )
    .unwrap() as u32;
    if result >= 0x80000000 {
        return Err(Malformed(
            String::from_utf8(message[..meta[1] as usize].to_vec()).unwrap(),
        ));
    }
    offsets.truncate(result as usize);
    let mut views = Vec::with_capacity(offsets.len());
    for (i, start) in offsets.iter().enumerate() {
        let at = *start as usize;
        let end = offsets.get(i + 1).map_or(bytes.len(), |&n| n as usize);
        let code = u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
        views.push(Record {
            op: Op::from_code(code).unwrap(),
            raw: &bytes[at + 8..end],
        });
    }
    Ok(views)
}
/// Header-only text scan.
pub fn draws_text(bytes: &[u8]) -> bool {
    ffi::canvas_draws_text(bytes).unwrap()
}
/// Validate a generation and retain IDs through the first failure.
pub fn check(bytes: &[u8], ids: &mut Vec<u32>) -> Result<usize, Malformed> {
    let initial = ids.len();
    let mut msg = [0; 768];
    let mut meta = [0; 2];
    ids.resize(initial + bytes.len() / 8, 0);
    let result = ffi::canvas_index(
        bytes,
        true,
        ids,
        initial.try_into().unwrap(),
        &mut [],
        &mut msg,
        &mut meta,
    )
    .unwrap();
    ids.truncate((result >> 32) as usize);
    if result as u32 >= 0x80000000 {
        return Err(Malformed(
            String::from_utf8(msg[..meta[1] as usize].to_vec()).unwrap(),
        ));
    }
    Ok(result as u32 as usize)
}
/// Read a bounded list of display lines.
pub fn describe(bytes: &[u8], max_lines: usize, max_bytes: usize) -> Vec<String> {
    let mut dst = vec![0; 256];
    let n = loop {
        let n = ffi::canvas_describe(
            bytes,
            max_lines.try_into().unwrap_or(u32::MAX),
            max_bytes as u64,
            &mut dst,
        )
        .unwrap();
        if n >= 0 {
            break n as usize;
        }
        dst.resize(dst.len() * 2, 0);
    };
    let mut p = 0;
    let mut lines = vec![];
    while p < n {
        let len = u32::from_le_bytes(dst[p..p + 4].try_into().unwrap()) as usize;
        p += 4;
        lines.push(String::from_utf8(dst[p..p + len].to_vec()).unwrap());
        p += len;
    }
    lines
}
/// Append Unicode scalar words.
pub fn text_operands(s: &str, out: &mut Vec<f64>) {
    let start = out.len();
    out.resize(start + s.len(), 0.);
    let n = ffi::canvas_text_operands(s.as_bytes(), &mut out[start..]).unwrap();
    assert!(n >= 0);
    out.truncate(start + n as usize)
}
/// Read text after the fixed operands.
pub fn text_at(r: &Record<'_>, from: usize) -> String {
    let mut bytes = vec![0; r.raw.len() / 2];
    let n = ffi::canvas_text_at(r.raw, from.try_into().unwrap_or(u32::MAX), &mut bytes).unwrap();
    bytes.truncate(n as usize);
    String::from_utf8(bytes).unwrap()
}
impl std::fmt::Display for Malformed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut buf = vec![0; self.0.len() + 32];
        let n = ffi::canvas_malformed(self.0.as_bytes(), &mut buf).unwrap();
        f.write_str(std::str::from_utf8(&buf[..n as usize]).unwrap())
    }
}
