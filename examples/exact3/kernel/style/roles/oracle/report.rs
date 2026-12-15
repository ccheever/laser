fn packed(kind: u8, id: u16, dark: bool, color: Color) -> u64 {
    let key = u64::from(kind) * 256 + u64::from(id);
    (key << 33) | (u64::from(dark) << 32) | u64::from(color.0)
}
pub fn set_reported(entries: impl IntoIterator<Item = (ColorValue, bool, Color)>) -> u64 {
    let input: Vec<_> = entries
        .into_iter()
        .map(|(c, dark, pixel)| match reference_key(c) {
            Some((1, id)) if platform(id).is_none() => u64::MAX,
            Some((kind, id)) => packed(kind, id, dark, pixel),
            None => u64::MAX,
        })
        .collect();
    let Ok(mut table) = REPORTED.write() else {
        return reported_generation();
    };
    let old: Vec<_> = table
        .iter()
        .map(|(&(k, id, d), &c)| packed(k, id, d, c))
        .collect();
    let mut out = vec![0; 2560];
    let result = k::ks_reports(&old, &input, &mut out).unwrap();
    if result >> 32 != 0 {
        *table = out[..result as u32 as usize]
            .iter()
            .map(|&x| {
                let id = (x >> 33) as u16;
                (
                    (
                        u8::from(id >= 256),
                        if id < 256 { id } else { id - 256 },
                        (x >> 32) & 1 != 0,
                    ),
                    Color(x as u32),
                )
            })
            .collect();
        GENERATION.fetch_add(1, Ordering::AcqRel);
    }
    reported_generation()
}
