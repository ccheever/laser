use crate::bridge::library as k;
use crate::parse::Reader;
use exact_diag::{ids, Applicability, Diagnostic, Fix};

pub fn public_location(file: &str) -> String {
    let mut dst = vec![0; file.len() + 1];
    let n = k::xcli_public_location(file.as_bytes(), &mut dst).unwrap() as usize;
    assert!(n <= dst.len());
    dst.truncate(n);
    String::from_utf8(dst).unwrap()
}
fn diagnostic(tag: u32, message: &str, place: Option<&str>, line: u32, column: u32) -> Diagnostic {
    let mut dst = vec![0; 512 + 2 * message.len() + place.unwrap_or_default().len()];
    let n = k::xcli_process_record(
        tag,
        message.as_bytes(),
        place.unwrap_or_default().as_bytes(),
        place.is_some(),
        line,
        column,
        &mut dst,
    )
    .unwrap();
    let mut r = Reader(&dst[..n as usize]);
    let id = match r.num() {
        1 => ids::CLI_INTERNAL,
        2 => ids::CLI_OUTPUT_FAILED,
        _ => unreachable!(),
    };
    let mut d = Diagnostic::new(id, r.text()).lost(r.text());
    if r.num() != 0 {
        d = d.expected(r.text())
    }
    if r.num() != 0 {
        d = d.actual(r.text())
    }
    let title = r.text();
    let argv = (0..r.num()).map(|_| r.text()).collect::<Vec<_>>();
    assert!(r.0.is_empty());
    d.fix(Fix::command(title, Applicability::None, argv))
}
pub fn internal(payload: &str, location: Option<&str>) -> Diagnostic {
    diagnostic(0, payload, location, 0, 0)
}
pub fn output_failed(stream: &str, error: &str) -> Diagnostic {
    diagnostic(3, stream, Some(error), 0, 0)
}
pub fn panic_record(info: &std::panic::PanicHookInfo) -> Diagnostic {
    let payload = info.payload_as_str();
    let (file, line, column) = info
        .location()
        .map(|l| (Some(l.file()), l.line(), l.column()))
        .unwrap_or_default();
    diagnostic(
        if payload.is_some() { 1 } else { 2 },
        payload.unwrap_or_default(),
        file,
        line,
        column,
    )
}
