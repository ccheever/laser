use std::os::unix::ffi::OsStrExt;

pub fn compile_fields(e: &contract::CompileError) -> (Vec<u8>, Vec<u32>) {
    let mut bytes = Vec::new();
    let mut ends = Vec::new();
    for value in [e.pass, &e.id, &e.message] {
        bytes.extend(value.as_bytes());
        ends.push(u32::try_from(bytes.len()).unwrap());
    }
    let primary = std::iter::once((&e.span, e.file.as_deref(), ""));
    for (span, path, note) in primary.chain(
        e.related
            .iter()
            .map(|r| (&r.span, r.file.as_deref(), r.note.as_str())),
    ) {
        ends.extend([span.line, span.col, span.end_col, span.source_id]);
        ends.push(match path {
            Some(p) => {
                bytes.extend(p.as_os_str().as_bytes());
                u32::try_from(bytes.len()).unwrap()
            }
            None => u32::MAX,
        });
        bytes.extend(note.as_bytes());
        ends.push(u32::try_from(bytes.len()).unwrap());
    }
    (bytes, ends)
}

pub fn list_fields(ds: &[exact_diag::Diagnostic]) -> (Vec<u8>, Vec<u64>) {
    let mut bytes = Vec::new();
    let mut rows = Vec::new();
    for item in ds {
        if let Some(r) = &item.range {
            bytes.extend(r.file.as_bytes());
            rows.extend([bytes.len() as u64, r.line as u64, r.column as u64]);
        } else {
            rows.extend([u64::MAX, 0, 0]);
        }
        bytes.extend(item.message.as_bytes());
        rows.push(bytes.len() as u64);
    }
    (bytes, rows)
}
