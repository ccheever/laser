pub(crate) fn read(bytes: &[u8]) -> Axes {
    let mut v = [0; 4];
    let prefix = &bytes[..bytes.len().min(u32::MAX as usize)];
    let mut bits = asset_ffi::cl_font_axes_read(prefix, bytes.len() as u64, false, &mut v).unwrap();
    if bits == 5 {
        let start = v[0] as usize;
        let table = &bytes[start..start + v[1] as usize];
        bits = asset_ffi::cl_font_axes_read(table, bytes.len() as u64, true, &mut v).unwrap();
    }
    Axes {
        wght: (bits & 1 != 0).then(|| [v[0], v[1]].map(f32::from_bits)),
        wdth: (bits & 2 != 0).then(|| [v[2], v[3]].map(f32::from_bits)),
    }
}
