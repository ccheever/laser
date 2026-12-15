pub(crate) fn read(bytes: &[u8]) -> Axes {
    let mut v = [0; 4];
    let bits = asset_ffi::cl_font_axes_read(bytes, &mut v).unwrap();
    Axes {
        wght: (bits & 1 != 0).then(|| [v[0], v[1]].map(f32::from_bits)),
        wdth: (bits & 2 != 0).then(|| [v[2], v[3]].map(f32::from_bits)),
    }
}
