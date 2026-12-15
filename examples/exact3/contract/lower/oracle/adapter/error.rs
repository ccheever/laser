use contract_syntax::Span;

/// The Rust projection of a diagnostic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LowerError {
    /// Stable identifier.
    pub id: &'static str,
    /// Diagnostic text.
    pub message: String,
    /// Source extent including its opaque expression identity.
    pub span: Span,
}

impl std::fmt::Display for LowerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut bytes = vec![0; self.id.len() + self.message.len() + 32];
        let n = cl_ffi::cl_error_display(
            self.span.line,
            self.span.col,
            self.id.as_bytes(),
            self.message.as_bytes(),
            &mut bytes,
        )
        .unwrap();
        f.write_str(std::str::from_utf8(&bytes[..n as usize]).unwrap())
    }
}

fn one(id: &'static str, msg: String, span: Span, plural: bool) -> LowerError {
    let coords = [span.source_id, span.line, span.col, span.end_col, 0];
    let mut data = vec![0; id.len() + msg.len()];
    let mut row = [0; 9];
    let call = if plural {
        cl_ffi::cl_err_one
    } else {
        cl_ffi::cl_err
    };
    assert_eq!(
        call(id.as_bytes(), msg.as_bytes(), &coords, &mut data, &mut row).unwrap(),
        1
    );
    // Keep Rust's opaque occurrence and static ID alive across the projection.
    assert_eq!(&row[4..], &coords);
    assert_eq!(&data[row[0] as usize..row[1] as usize], id.as_bytes());
    let message = String::from_utf8(data[row[2] as usize..row[3] as usize].to_vec()).unwrap();
    LowerError { id, message, span }
}

pub(crate) fn err_one(id: &'static str, message: impl Into<String>, span: Span) -> Vec<LowerError> {
    vec![one(id, message.into(), span, true)]
}

pub(crate) fn err<T>(
    id: &'static str,
    message: impl Into<String>,
    span: Span,
) -> Result<T, LowerError> {
    Err(one(id, message.into(), span, false))
}

pub(crate) fn operand<T: TryFrom<usize>>(
    n: usize,
    span: Span,
    what: impl FnOnce(u64) -> String,
) -> Result<T, LowerError> {
    let mut result = [0];
    let width = std::mem::size_of::<T>() as u32 * 8;
    match cl_ffi::cl_operand(n as u64, width, &mut result).unwrap() {
        0 => Ok(T::try_from(result[0] as usize).ok().unwrap()),
        1 => err(OPERAND_LIMIT, what(result[0]), span),
        _ => panic!("invalid operand projection"),
    }
}

pub(crate) fn next_local(locals: &mut u16, span: Span) -> Result<u16, LowerError> {
    let r = cl_ffi::cl_next_local((*locals).into()).unwrap();
    *locals = r as u16;
    match (r >> 32) as u32 {
        u32::MAX => {
            let mut dst = [0; 256];
            let n = cl_ffi::cl_local_limit(&mut dst).unwrap();
            err(
                OPERAND_LIMIT,
                std::str::from_utf8(&dst[..n as usize]).unwrap(),
                span,
            )
        }
        slot => Ok(slot as u16),
    }
}

pub(crate) fn pack(list: &[LowerError]) -> (Vec<u8>, Vec<u32>) {
    let mut bytes = Vec::new();
    let mut rows = Vec::new();
    for d in list {
        for s in [d.id, d.message.as_str()] {
            rows.push(u32::try_from(bytes.len()).unwrap());
            bytes.extend_from_slice(s.as_bytes());
            rows.push(u32::try_from(bytes.len()).unwrap());
        }
        rows.extend([d.span.source_id, d.span.line, d.span.col, d.span.end_col, 0]);
    }
    (bytes, rows)
}

fn select(list: Vec<LowerError>, limit: usize, split: Option<u32>) -> Vec<LowerError> {
    let (data, rows) = pack(&list);
    let mut order = vec![0; list.len()];
    let limit = u32::try_from(limit).unwrap_or(u32::MAX);
    let n = match split {
        Some(i) => cl_ffi::cl_merge_refusals(&data, &rows, i, limit, &mut order),
        None => cl_ffi::cl_distinct_errors(&data, &rows, limit, &mut order),
    }
    .unwrap();
    order[..n as usize]
        .iter()
        .map(|&i| list[i as usize].clone())
        .collect()
}
pub(crate) fn merge_refusals(
    mut all: Vec<LowerError>,
    fatal: Vec<LowerError>,
    limit: usize,
) -> Vec<LowerError> {
    let split = u32::try_from(all.len()).unwrap();
    all.extend(fatal);
    select(all, limit, Some(split))
}
pub(crate) fn distinct_errors(
    errors: impl IntoIterator<Item = LowerError>,
    limit: usize,
) -> Vec<LowerError> {
    select(errors.into_iter().collect(), limit, None)
}
