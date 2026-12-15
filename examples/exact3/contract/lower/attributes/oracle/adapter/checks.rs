pub fn check_attr(
    attrs: &[Attr],
    call: fn(&[u8], &mut [u8]) -> Result<u64, cl_ffi::LaserError>,
) -> Result<(), LowerError> {
    let a = Stream::attrs(attrs);
    let mut dst = [0; 512];
    let r = call(&a.data, &mut dst).unwrap();
    if r == 0 {
        return Ok(());
    }
    let i = a.offsets.binary_search(&((r >> 32) as u32)).unwrap();
    Err(error(&dst[..r as u32 as usize], attrs[i].span))
}
