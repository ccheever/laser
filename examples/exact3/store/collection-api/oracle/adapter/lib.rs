pub(crate) fn status(code: u32) -> Result<(), Invalid> {
    if code == 0 {
        return Ok(());
    }
    use Invalid::*;
    Err([
        Version, Length, Tag, Trailing, Number, Text, Source, Collection, Shape, Projection, Span,
        Page,
    ][code as usize - 1])
}

fn require(condition: bool, error: Invalid) -> Result<(), Invalid> {
    status(ca_boundary::ffi::ca_require(condition, error as u32 + 1).unwrap())
}
