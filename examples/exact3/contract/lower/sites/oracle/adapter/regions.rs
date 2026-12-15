pub(crate) fn check_regions(&self, regions: usize, at: Span) -> Result<(), crate::LowerError> {
    let mut bytes = [0; 224];
    let n = cl_ffi::cl_sites_check_regions(
        regions.try_into().unwrap(),
        self.regions.len().try_into().unwrap(),
        self.region_spans.len().try_into().unwrap(),
        &mut bytes,
    )
    .unwrap() as usize;
    if n == 0 {
        return Ok(());
    }
    let id = "lower-region-sites";
    let message = std::str::from_utf8(&bytes[..n])
        .unwrap()
        .strip_prefix(id)
        .unwrap()
        .to_owned();
    Err(crate::LowerError {
        id,
        message,
        span: at,
    })
}
