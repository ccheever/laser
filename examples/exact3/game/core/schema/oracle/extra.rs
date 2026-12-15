#[test]
fn harvest_column() {
    let reg = Camp::registration();
    let f = encode(&fighter());
    let id = Fighter::ID;
    crate::rows(&reg, id, 0, &[]);
    crate::rows(&reg, id, 0, &f);
    crate::rows(&reg, id, 1, &f);
    crate::rows(&reg, id, 2, &[&f[..], &f[..]].concat());
    crate::rows(&reg, id, 1, &[&f[..], &[7]].concat());
    let mut seed = 0x5a17u32;
    for _ in 0..16 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut bytes = f.clone();
        let i = seed as usize % f.len();
        bytes[i] ^= (seed >> 24) as u8;
        crate::rows(&reg, id, 1, &bytes);
    }
    for n in [0, 1, 7, 10, 20, 30, 40] {
        crate::rows(&reg, id, 1, &f[..n]);
    }
    let mut nan = f;
    nan[..4].copy_from_slice(&0xffa00000u32.to_le_bytes());
    crate::rows(&reg, id, 1, &nan);
    let pack = Pack {
        table: Shared::new(Table {
            rows: vec![0.5, 1.5],
        }),
        items: vec![2; 3],
        label: "pack 2".into(),
    };
    crate::rows(&reg, Pack::ID, 1, &encode(&pack));
}
