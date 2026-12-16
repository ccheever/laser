use port_canvas::ffi;
/// Read the list headers and borrow the validated operand spans.
pub fn records(bytes: &[u8]) -> Result<Vec<Record<'_>>, Malformed> {
    if bytes.len() > WINDOW {
        let mut views = vec![];
        windows(bytes, 1, &mut vec![], Some(&mut views))?;
        return Ok(views);
    }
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
    if bytes.len() > WINDOW {
        return windows(bytes, 0, &mut vec![], None).unwrap() != 0;
    }
    ffi::canvas_draws_text(bytes).unwrap()
}
/// Validate a generation and retain IDs through the first failure.
pub fn check(bytes: &[u8], ids: &mut Vec<u32>) -> Result<usize, Malformed> {
    if bytes.len() > WINDOW {
        return windows(bytes, 2, ids, None);
    }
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
        dst.resize({ assert!(dst.len() < u32::MAX as usize, "output reaches the 2^32-1 element K slice limit"); (dst.len() * 2).min(u32::MAX as usize) }, 0);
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

// K returns the next absolute offset, the opcode and the number of live
// object ids. A view borrows the caller's storage even across windows.
const WINDOW: usize = 1 << 20;
fn windows<'a>(
    bytes: &'a [u8],
    mode: u32,
    ids: &mut Vec<u32>,
    mut views: Option<&mut Vec<Record<'a>>>,
) -> Result<usize, Malformed> {
    let mut at = 0;
    let mut count = 0;
    let mut msg = [0; 768];
    let error =
        |msg: &[u8], n: u32| Malformed(String::from_utf8(msg[..n as usize].to_vec()).unwrap());
    while at < bytes.len() {
        let mut info = [0; 4];
        let used = ids.len();
        ids.push(0);
        let end = ffi::canvas_window(
            &bytes[at..bytes.len().min(at + WINDOW)],
            at as u64,
            bytes.len() as u64,
            mode,
            ids,
            used.try_into().unwrap(),
            &mut msg,
            &mut info,
        )
        .unwrap() as usize;
        ids.truncate(info[2] as usize);
        if end == 0 {
            return if mode == 0 {
                Ok(info[0] as usize)
            } else {
                Err(error(&msg, info[0]))
            };
        }
        if at != 0 {
            let raw = &bytes[at + 8..end];
            if info[3] != 0 {
                for part in raw.chunks(WINDOW) {
                    let n = ffi::canvas_finite_window(part, info[1], &mut msg).unwrap();
                    if n != 0 {
                        return Err(error(&msg, n));
                    }
                }
            }
            if let Some(v) = views.as_mut() {
                v.push(Record {
                    op: Op::from_code(info[1]).unwrap(),
                    raw,
                });
            }
            count += 1;
        }
        at = end;
    }
    Ok(if mode == 0 { 0 } else { count })
}
