// The request reader supplies individual UTF-8 lines bounded to 8 KiB,
// names from those lines or the OS, and the bound TCP port.
type Answer = (u16, &'static str, Vec<u8>);
include!(concat!(env!("K_ABI"), "/studio.rs"));

fn observe(id: usize) {
    #[cfg(test)]
    {
        use std::io::Write;
        use std::sync::atomic::{AtomicUsize, Ordering};
        static SEEN: AtomicUsize = AtomicUsize::new(0);
        let bit = 1 << id;
        if SEEN.fetch_or(bit, Ordering::Relaxed) & bit == 0 {
            if let Some(file) = std::env::var_os("STUDIO_HTTP_TRACE") {
                let mut sink = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(file)
                    .unwrap();
                sink.write_all(&[u8::try_from(id).unwrap()]).unwrap();
            }
        }
    }
    let _ = id;
}

fn failure(code: i64, s: &str) -> Answer {
    let mut msg = [0; 64];
    let n = ffi::studio_http_error(code, s.as_bytes(), &mut msg).unwrap();
    let status = ffi::studio_http_status(code).unwrap();
    (
        u16::try_from(status).unwrap(),
        "text/plain",
        msg[..usize::try_from(n).unwrap()].to_vec(),
    )
}

pub fn parse_content_length(raw: &str) -> Result<usize, Answer> {
    let n = ffi::studio_length(raw.as_bytes()).unwrap();
    observe(0);
    usize::try_from(n).map_err(|_| failure(n, raw))
}

pub fn strip_http_crlf(line: &str) -> Result<&str, Answer> {
    let n = ffi::studio_line(line.as_bytes()).unwrap();
    observe(1);
    Ok(&line[..usize::try_from(n).map_err(|_| failure(n, line))?])
}

pub fn trim_http_ows(s: &str) -> &str {
    let pair = ffi::studio_ows(s.as_bytes()).unwrap();
    observe(2);
    &s[usize::try_from(pair >> 32).unwrap()..usize::try_from(pair & 0xffff_ffff).unwrap()]
}

pub fn is_header_token(b: u8) -> bool {
    let r = ffi::studio_token(b).unwrap();
    observe(3);
    r
}

pub fn is_safe_segment(name: &str) -> bool {
    let r = ffi::studio_segment(name.as_bytes()).unwrap();
    observe(4);
    r
}

pub fn allowed_host(port: u16, host: &str) -> bool {
    let r = ffi::studio_endpoint(host.as_bytes(), port.into(), false).unwrap();
    observe(5);
    r
}

pub fn allowed_origin(port: u16, origin: &str) -> bool {
    let r = ffi::studio_endpoint(origin.as_bytes(), port.into(), true).unwrap();
    observe(6);
    r
}

pub fn reason(status: u16) -> String {
    let mut text = [0; 32];
    let n = ffi::studio_reason(status.into(), &mut text).unwrap();
    observe(7);
    std::str::from_utf8(&text[..usize::try_from(n).unwrap()])
        .unwrap()
        .to_string()
}

pub fn decode(segment: &str) -> String {
    // Each malformed byte can expand to at most one replacement scalar.
    let mut work = vec![0; segment.len()];
    let mut bytes = vec![0; segment.len().checked_mul(3).unwrap()];
    let n = ffi::studio_decode(segment.as_bytes(), &mut work, &mut bytes).unwrap();
    observe(8);
    bytes.truncate(usize::try_from(n).unwrap());
    String::from_utf8(bytes).unwrap()
}
