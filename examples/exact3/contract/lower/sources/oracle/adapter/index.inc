
pub fn index<'a>(names: impl Iterator<Item = &'a str>, name: &str) -> Option<usize> {
    let mut p = Pack::default();
    for n in names {
        let r = p.text(n);
        p.rows.extend(r);
    }
    let result = cl_ffi::cl_sources_index(&p.data, &p.rows, name.as_bytes()).unwrap();
    (result != u32::MAX).then_some(result as usize)
}
