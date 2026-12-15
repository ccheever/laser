fn stack_stream(theme: &[crate::theme::ThemeEntry]) -> (Vec<u8>, usize) {
    let mut data = vec![];
    let mut records = 0;
    for entry in theme {
        data.push(entry.kind as u8);
        data.extend(u32::try_from(entry.slices.len() + 1).unwrap().to_le_bytes());
        for v in std::iter::once(&entry.value).chain(&entry.slices) {
            data.extend(u32::try_from(v.len()).unwrap().to_le_bytes());
            data.extend(v.as_bytes());
            records += 1;
        }
    }
    (data, records)
}
