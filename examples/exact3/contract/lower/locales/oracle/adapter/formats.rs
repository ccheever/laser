/// The baked formatting record for one table.
pub fn record(tag: &str) -> String {
    let mut dst = vec![0; 8192];
    let n = cl_ffi::cl_formats_record(tag.as_bytes(), &mut dst).unwrap();
    assert_ne!(n, u32::MAX);
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}
/// Locale records in table order if the formatter needs a table.
pub fn records<'a>(tables: impl IntoIterator<Item = &'a str>) -> Option<Vec<String>> {
    let mut tags = vec![];
    let mut ends = vec![];
    for tag in tables {
        tags.extend(tag.as_bytes());
        ends.push(tags.len().try_into().unwrap());
    }
    let mut offsets = vec![0; ends.len()];
    let mut dst = vec![
        0;
        crate::locales_projection::format_capacity(ends.len())
            .expect("format batch exceeds ABI byte count")
    ];
    match cl_ffi::cl_formats_records(&tags, &ends, &mut dst, &mut offsets).unwrap() {
        0 => None,
        u32::MAX => panic!("invalid format projection"),
        _ => {
            let mut start = 0;
            Some(
                offsets
                    .into_iter()
                    .map(|end| {
                        let s = String::from_utf8(dst[start..end as usize].to_vec()).unwrap();
                        start = end as usize;
                        s
                    })
                    .collect(),
            )
        }
    }
}
