fn ks_storage_text(w: &mut String, schema: &Schema, mode: u32) {
    let (rows, nums) = ks_pack_storage(schema);
    let colors = ks_roles(&schema.colors);
    let mut dst = vec![0; 1024];
    let mut scratch = vec![0; 16];
    loop {
        let n = laser_style::ks_emit_storage(mode, &rows, &nums, &colors, &mut scratch, &mut dst)
            .unwrap();
        match n {
            -1 => panic!("invalid schema storage transport"),
            n if n < 0 => dst.resize((-2 - n) as usize, 0),
            n if n >= 1 << 33 => scratch.resize((n as u32) as usize, 0),
            n if n >= 1 << 32 => panic!(
                "{}",
                std::str::from_utf8(&dst[..(n as u32) as usize]).unwrap()
            ),
            n => {
                w.push_str(std::str::from_utf8(&dst[..n as usize]).unwrap());
                return;
            }
        }
    }
}
fn emit_style_storage(w: &mut String, schema: &Schema) {
    ks_storage_text(w, schema, 0)
}
fn emit_rare(w: &mut String, schema: &Schema) {
    ks_storage_text(w, schema, 1)
}
fn emit_cold(w: &mut String, schema: &Schema) {
    ks_storage_text(w, schema, 2)
}
fn emit_separate(w: &mut String, schema: &Schema) {
    ks_storage_text(w, schema, 3)
}
