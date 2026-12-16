#![allow(dead_code, unused_imports)]
mod k {
    include!(env!("STORE_BINDINGS"));
}
mod bytes;
struct Stream(u32);
impl Stream {
    fn next(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }
}

fn main() {
    let seed = 0x1183_0043;
    let mut stream = Stream(seed);
    let (mut cases, mut messages, mut receipts) = (0, 0, 0);
    let mut locations = 0;
    let mut notices = 0;
    for case in 0..1_000_000 {
        let payload = stream.next().to_le_bytes();
        let (text, bytes) = bytes::compare(case, &mut stream, &payload);
        locations += u32::from(location(case, u32::from_le_bytes(payload)));
        bytes::notice(case, u32::from_le_bytes(payload));
        notices += 1;
        cases += 1;
        messages += u32::from(text);
        receipts += u32::from(bytes);
    }
    println!("{seed},{cases},{messages},{receipts},{locations},{notices}");
}

fn location(case: u32, value: u32) -> bool {
    let bytes = value.to_le_bytes();
    let file: &[u8] = match case % 6 {
        0 => b"",
        1 => b"a:b\n\0",
        2 => "λ/🦀.rs".as_bytes(),
        _ => &bytes,
    };
    let at = k::GsAt {
        file: k::GsSpan { first: 0, count: file.len() as u32 },
        line: if case % 11 == 0 { 0 } else { value },
        column: if case % 13 == 0 { u32::MAX } else { case },
    };
    let mut out = [0x5a; 48];
    let cap = if case & 1 == 0 { 48 } else { (case % 32) as usize };
    let n = k::gs_at_text(&mut out[..cap], file, at).unwrap();
    let expected = std::str::from_utf8(file).ok()
        .filter(|_| at.line != 0 && at.column != 0)
        .map(|f| format!("{f}:{}:{}", at.line, at.column))
        .filter(|s| s.len() <= cap);
    let size = expected.as_ref().map_or(u32::MAX, |s| s.len() as u32);
    assert_eq!(n, size, "case {case} {file:?} {at:?} cap={cap}");
    if let Some(s) = expected { assert_eq!(&out[..n as usize], s.as_bytes(), "case {case}"); }
    else { assert_eq!(out, [0x5a; 48], "case {case}"); }
    n != u32::MAX
}
