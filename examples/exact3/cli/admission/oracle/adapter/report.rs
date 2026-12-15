use crate::{bridge::library as k, parse::Reader};

fn issue(
    cwd: &Path,
    item: &contract::CheckDiagnostic,
    rel_file: &str,
    source: Option<&str>,
) -> (Diagnostic, String, Option<Value>) {
    let err = &item.error;
    let (expected, hole) = match item.hole.as_ref() {
        Some(h) => (
            h.expected.as_str(),
            contract::edits::hole_info_json(h).to_string(),
        ),
        None => ("", String::new()),
    };
    let info = [
        err.span.line,
        err.span.col,
        err.span.end_col,
        err.is_warning() as u32,
        source.is_some() as u32,
        !item.fixes.is_empty() as u32,
    ];
    let mut buf = vec![
        0;
        512 + 8 * (err.id.len() + rel_file.len())
            + 2 * err.message.len()
            + expected.len()
            + hole.len()
    ];
    let n = k::xcli_check_issue(
        err.id.as_bytes(),
        err.message.as_bytes(),
        rel_file.as_bytes(),
        source.unwrap_or_default().as_bytes(),
        expected.as_bytes(),
        hole.as_bytes(),
        &info,
        &mut buf,
    )
    .unwrap();
    let mut r = Reader(&buf[..usize::try_from(n).unwrap()]);
    let mut diag = Diagnostic::new(report_id(r.num()), r.text());
    let hole = match r.num() {
        0 => None,
        1 => {
            diag = diag.actual(r.text());
            None
        }
        2 => {
            diag = diag.expected(r.text()).actual(r.text());
            Some(serde_json::from_str(&r.text()).unwrap())
        }
        _ => unreachable!(),
    };
    if r.num() != 0 {
        diag = diag.range(Range {
            file: rel_file.to_owned(),
            start: r.num(),
            end: r.num(),
            line: r.num(),
            column: r.num(),
        });
    }
    match r.num() {
        0 => {}
        1 => {
            diag = diag.fix(Fix::command(
                r.text(),
                Applicability::None,
                [r.text(), r.text(), r.text()],
            ))
        }
        2 => {
            for fix in &item.fixes {
                diag = diag.fix(to_diag_fix(cwd, fix))
            }
        }
        _ => unreachable!(),
    }
    let line = r.text();
    assert!(r.0.is_empty());
    (diag, line, hole)
}

fn report_line(target: &str, host: &str, diagnostic: &Diagnostic) -> (usize, String) {
    let range = diagnostic.range.as_ref();
    let file = range.map(|r| r.file.as_str()).unwrap_or_default();
    let line = range.map(|r| r.line).unwrap_or_default();
    let mut buf = vec![0; 96 + target.len() + host.len() + file.len() + diagnostic.message.len()];
    let n = k::xcli_check_target(
        target.as_bytes(),
        host.as_bytes(),
        file.as_bytes(),
        diagnostic.message.as_bytes(),
        range.is_some(),
        diagnostic.severity == exact_diag::Severity::Error,
        line as u64,
        &mut buf,
    )
    .unwrap();
    let mut r = Reader(&buf[..usize::try_from(n).unwrap()]);
    (r.num(), std::str::from_utf8(r.0).unwrap().to_string())
}

fn publish_report(
    target: &str,
    host: Option<&str>,
    ok: bool,
    errors: usize,
    holes: Vec<Value>,
    lines: Vec<String>,
    findings: Vec<Diagnostic>,
) -> Outcome {
    fn pack(rows: impl Iterator<Item = String>) -> Vec<u8> {
        let mut buf = Vec::new();
        for s in rows {
            buf.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
            buf.extend(s.as_bytes());
        }
        buf
    }
    let lines = pack(lines.into_iter());
    let holes = pack(holes.into_iter().map(|h| h.to_string()));
    let mut buf =
        vec![
            0;
            256 + 7 * target.len() + host.unwrap_or_default().len() + holes.len() + lines.len()
        ];
    let n = k::xcli_check_report(
        target.as_bytes(),
        host.unwrap_or_default().as_bytes(),
        &holes,
        &lines,
        host.is_some(),
        ok,
        !findings.is_empty(),
        errors as u64,
        &mut buf,
    )
    .unwrap();
    let mut r = Reader(&buf[..usize::try_from(n).unwrap()]);
    let value = serde_json::from_str(&r.text()).unwrap();
    let mut out = Outcome::new(value, std::str::from_utf8(r.0).unwrap().to_owned());
    out.findings = findings;
    out
}
