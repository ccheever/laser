pub(crate) fn record_fonts() {
    let mut fonts = Fonts::new();
    let mut v = vec![];
    let mut count = 0;
    for family in 0..=4 {
        for italic in [false, true] {
            for weight in [0, 599, 600, 900] {
                let base = FontId::generic(family, italic);
                let id = fonts.resolve_font(base, 16., weight);
                let name = fonts.font(id).postscript_name();
                let slot = fonts
                    .generic_faces
                    .iter()
                    .enumerate()
                    .find_map(|(i, &x)| x.map(|_| i))
                    .unwrap();
                let mut names = [0; 64];
                let n = laser_ct::ffi::ct_generic(slot as u32, 0, &mut names).unwrap();
                if n > 0 {
                    assert_eq!(name.as_bytes(), &names[..n as usize]);
                }
                v.extend(base.0.to_le_bytes());
                v.extend(weight.to_le_bytes());
                v.push(slot as u8);
                v.push(n as u8);
                if n > 0 {
                    v.extend(name.as_bytes());
                }
                fonts = Fonts::new();
                count += 1;
            }
        }
    }
    println!("fonts {count}");
    std::fs::write("fonts.bin", v).unwrap();
}
