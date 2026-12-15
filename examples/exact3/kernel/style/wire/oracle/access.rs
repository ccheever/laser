#[doc(hidden)]
pub fn ks_timing_probe(r: &mut crate::wire::codec::Reader<'_>) -> Result<(), crate::DecodeError> {
    r.timing_function().map(drop)
}
