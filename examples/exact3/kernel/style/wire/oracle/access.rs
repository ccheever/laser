#[doc(hidden)]
pub fn ks_timing_probe(
    r: &mut crate::wire::codec::Reader<'_>,
    w: &mut crate::wire::codec::Writer,
) -> Result<(), crate::DecodeError> {
    w.timing_function(&r.timing_function()?);
    Ok(())
}
