use crate::CompileError;

/// Render the selected source line and caret.
pub fn excerpt(error: &CompileError) -> String {
    excerpt_with(error, |_| None)
}

pub(crate) fn excerpt_with(
    error: &CompileError,
    overlay: impl FnOnce(&std::path::Path) -> Option<String>,
) -> String {
    let mut dst = [0; 1024];
    let span = error.span;
    let mut step = |phase, text: &[u8]| {
        cli_k::cli_excerpt(
            error.file.is_some(),
            span.line,
            span.col,
            span.end_col,
            phase,
            text,
            &mut dst,
        )
        .expect("K excerpt trap")
    };
    let mut reply = step(0, &[]);
    if reply == -4 {
        reply = match overlay(error.file.as_deref().unwrap()) {
            Some(text) => step(2, text.as_bytes()),
            None => step(1, &[]),
        };
    }
    if reply == -5 {
        reply = match std::fs::read(error.file.as_deref().unwrap()) {
            Ok(bytes) => step(3, &bytes),
            Err(_) => step(4, &[]),
        };
    }
    String::from_utf8(dst[..usize::try_from(reply).unwrap()].to_vec()).unwrap()
}

#[cfg(test)]
fn quoted(s: &str, line: u32, col: u32, end: u32) -> String {
    let mut dst = [0; 1024];
    let n = cli_k::cli_quoted(s.as_bytes(), line, col, end, &mut dst).unwrap();
    String::from_utf8(dst[..usize::try_from(n).unwrap()].to_vec()).unwrap()
}

fn bytes(buf: &mut Vec<u8>, value: &[u8]) -> [u32; 2] {
    let start = u32::try_from(buf.len()).unwrap();
    buf.extend_from_slice(value);
    [start, u32::try_from(buf.len()).unwrap()]
}

/// Return errors in the index order selected by the K owner.
pub fn cap_diagnostics(all: Vec<CompileError>) -> Vec<CompileError> {
    let mut buf = Vec::new();
    let mut rows = Vec::with_capacity(all.len() * 9);
    for e in &all {
        rows.extend(bytes(&mut buf, e.id.as_bytes()));
        rows.extend(e.file.as_ref().map_or([u32::MAX; 2], |p| {
            bytes(&mut buf, p.as_os_str().as_encoded_bytes())
        }));
        rows.extend([e.span.source_id, e.span.line, e.span.col]);
        rows.extend(bytes(&mut buf, e.message.as_bytes()));
    }
    let mut slots = vec![0; all.len() * 2];
    let mut indices = vec![0; all.len()];
    let n = cli_k::cli_cap_diagnostics(&buf, &rows, &mut slots, &mut indices).unwrap();
    let mut errors: Vec<_> = all.into_iter().map(Some).collect();
    indices[..usize::try_from(n).unwrap()]
        .iter()
        .map(|&i| errors[i as usize].take().unwrap())
        .collect()
}
