use ss_bindings::routes::ffi as message_ffi;
impl fmt::Display for JsonlDiagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let fix = self.fix.as_deref().unwrap_or("");
        let mut buf = vec![
            0;
            64 + self.op.len()
                + self.field.len()
                + self.code.len()
                + self.message.len()
                + fix.len()
        ];
        let n = message_ffi::ss_display(
            self.line as u64,
            self.op.as_bytes(),
            self.field.as_bytes(),
            self.code.as_bytes(),
            self.message.as_bytes(),
            fix.as_bytes(),
            self.fix.is_some(),
            &mut buf,
        )
        .map_err(|_| fmt::Error)?;
        if n == 0 {
            return Err(fmt::Error);
        }
        f.write_str(std::str::from_utf8(&buf[..n as usize]).map_err(|_| fmt::Error)?)
    }
}
pub(crate) fn describe(
    line: usize,
    status: u32,
    op: &str,
    key: &str,
    hint: &[u8],
) -> JsonlDiagnostic {
    let mut ends = [0; 4];
    let mut buf = vec![0; 512 + op.len() + 2 * key.len() + hint.len()];
    assert!(message_ffi::ss_describe(
        status,
        op.as_bytes(),
        key.as_bytes(),
        hint,
        &mut buf,
        &mut ends
    )
    .unwrap());
    let mut parts = ends.into_iter().scan(0, |start, end| {
        let s = std::str::from_utf8(&buf[*start..end as usize]).unwrap();
        *start = end as usize;
        Some(s)
    });
    let code = parts.next().unwrap();
    let field = parts.next().unwrap();
    let message = parts.next().unwrap();
    let fix = parts.next().filter(|s| !s.is_empty()).map(str::to_owned);
    JsonlDiagnostic::new(line, op, field, code, message, fix)
}
pub(crate) fn diag_to_wire_error(diag: JsonlDiagnostic) -> WireError {
    match message_ffi::ss_wire_error(diag.code.as_bytes()).unwrap() {
        0 => WireError::InvalidTag,
        1 => WireError::NonTextStringSink,
        2 => WireError::UnsupportedNodeKind,
        3 => WireError::CyclicParent,
        4 => WireError::CyclicFormula,
        5 => WireError::BudgetExceeded,
        _ => unreachable!(),
    }
}
