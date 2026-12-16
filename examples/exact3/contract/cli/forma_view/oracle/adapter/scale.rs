pub fn row(name: &str) -> Option<&'static ScaleRow> {
    let index = fv_design_bindings::cli_fv_scale_index(name.as_bytes()).unwrap();
    if let Some(path) = std::env::var_os("FV_SCALE_TRACE") {
        use std::io::Write;
        let mut record = (name.len() as u64).to_le_bytes().to_vec();
        record.extend_from_slice(name.as_bytes());
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .unwrap()
            .write_all(&record)
            .unwrap();
    }
    SCALE.get(index as usize)
}
