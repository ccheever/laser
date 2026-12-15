fn generate(schema: &Schema) -> String {
    let (rows, nums) = ks_pack_storage(schema);
    let colors = ks_roles(&schema.colors);
    let names = ks_keywords(schema);
    let mut dst = vec![0; 1024];
    let mut scratch = vec![0; 64];
    loop {
        let n = laser_style::ks_generate(&rows, &nums, &colors, &names, &mut scratch, &mut dst)
            .unwrap();
        match n {
            -1 => panic!("invalid generator transport"),
            n if n < 0 => dst.resize((-2 - n) as usize, 0),
            n if n >= 1 << 33 => scratch.resize((n as u32) as usize, 0),
            n if n >= 1 << 32 => panic!(
                "{}",
                std::str::from_utf8(&dst[..(n as u32) as usize]).unwrap()
            ),
            n => {
                dst.truncate(n as usize);
                return String::from_utf8(dst).unwrap();
            }
        }
    }
}
