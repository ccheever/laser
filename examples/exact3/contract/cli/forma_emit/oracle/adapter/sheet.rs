pub fn sheet(css: &[u8], dst: &mut [u8]) -> Result<i64, ffi::LaserError> {
    let n = css.len() + 1;
    ffi::cli_fe_cascade(
        css,
        &mut vec![0; n],
        &mut vec![0; n],
        &mut vec![0; n],
        &mut vec![0; 4 * n],
        dst,
    )
}
