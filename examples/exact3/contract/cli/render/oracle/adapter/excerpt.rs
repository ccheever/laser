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
        if matches!(phase, 2 | 3) && (FORCE_PAGES || text.len() > WINDOW) {
            return paged_quote(text, false, span.line, span.col, span.end_col, &mut dst);
        }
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
    let n = if FORCE_PAGES || s.len() > WINDOW {
        paged_quote(s.as_bytes(), true, line, col, end, &mut dst)
    } else {
        cli_k::cli_quoted(s.as_bytes(), line, col, end, &mut dst).unwrap()
    };
    String::from_utf8(dst[..usize::try_from(n).unwrap()].to_vec()).unwrap()
}

fn bytes(buf: &mut Vec<u8>, value: &[u8]) -> [u32; 2] {
    let start = u32::try_from(buf.len()).unwrap();
    buf.extend_from_slice(value);
    [start, u32::try_from(buf.len()).unwrap()]
}

/// Return errors in the index order selected by the K owner.
pub fn cap_diagnostics(all: Vec<CompileError>) -> Vec<CompileError> {
    if FORCE_PAGES
        || all.len() > WINDOW / 9
        || all
            .iter()
            .flat_map(fields)
            .try_fold(WINDOW, |left, field| left.checked_sub(field.len()))
            .is_none()
    {
        return paged_cap(all);
    }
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

const FORCE_PAGES: bool = false;
const WINDOW: usize = 1 << 20;

fn page(bytes: &[u8], at: u64) -> &[u8] {
    let rest = &bytes[at as usize..];
    &rest[..rest.len().min(WINDOW)]
}

fn paged_quote(text: &[u8], direct: bool, line: u32, col: u32, end: u32, dst: &mut [u8]) -> i64 {
    let mut q = [0u64; 15];
    loop {
        let bytes = page(text, q[1]);
        let n = cli_k::cli_wide_quote(
            &mut q,
            bytes,
            text.len() as u64,
            direct,
            line,
            col,
            end,
            dst,
        )
        .unwrap();
        if n != -1 {
            return n;
        }
    }
}

fn fields(e: &CompileError) -> [&[u8]; 3] {
    [
        e.id.as_bytes(),
        e.message.as_bytes(),
        e.file
            .as_ref()
            .map_or(&[][..], |p| p.as_os_str().as_encoded_bytes()),
    ]
}

fn paged_cap(all: Vec<CompileError>) -> Vec<CompileError> {
    let mut slots = vec![0u64; all.len()];
    let mut indices = Vec::new();
    let mut q = [0u64; 11];
    while q[0] < all.len() as u64 {
        let a = &all[q[0] as usize];
        let b = &all[q[1] as usize];
        let tags = [
            a.span.source_id as u64,
            a.span.line as u64,
            a.span.col as u64,
            a.file.is_some() as u64,
            b.span.source_id as u64,
            b.span.line as u64,
            b.span.col as u64,
            b.file.is_some() as u64,
        ];
        let left = fields(a)[q[4] as usize];
        let right = fields(b)[q[4] as usize];
        let (x, y, slot) = (page(left, q[2]), page(right, q[3]), slots[q[5] as usize]);
        if cli_k::cli_wide_cap(
            &mut q,
            all.len() as u64,
            slot,
            &tags,
            x,
            y,
            left.len() as u64,
            right.len() as u64,
        )
        .unwrap()
            == 1
        {
            slots[q[5] as usize] = q[10] + 1;
            indices.push(q[10] as usize);
        }
    }
    let mut errors: Vec<_> = all.into_iter().map(Some).collect();
    indices
        .into_iter()
        .map(|i| errors[i].take().unwrap())
        .collect()
}
