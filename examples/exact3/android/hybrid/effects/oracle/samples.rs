#[cfg(feature = "app-modules")]
#[test]
fn ah_sample_bytes() {
    use exact_plan::Value;
    let mut seed = 0x75b3_a714_03d1_3465u64;
    let mut checked = 0;
    let mut accepted = 0;
    for i in 0..1_000_000 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let s = match i % 5 {
            0 => "",
            1 => "a\0\n",
            2 => "💧",
            3 => "repeated strings beyond inline",
            _ => "☃𐀀",
        };
        let mut b = match i % 16 {
            0 => vec![(i / 16) as u8],
            1 => [vec![0], seed.to_le_bytes().to_vec()].concat(),
            2 => vec![1, seed as u8],
            3 => Value::str(s).to_bytes(),
            4 => vec![2, 1, 0, 0, 0, seed as u8],
            5 => vec![3],
            6 => vec![4],
            7 => [vec![5; (seed % 68) as usize], vec![3]].concat(),
            8 => {
                Value::some(Value::list(vec![Value::str(s), Value::Number(seed as f64)])).to_bytes()
            }
            9 => Value::record(vec![Value::str(s), Value::str(s), Value::Bool(true)]).to_bytes(),
            10 => vec![6, 0, 0, 0, 0],
            11 => vec![7, 255, 255, 255, 255],
            12 => vec![2, 255, 255, 255, 255],
            13 => vec![2, 2, 0, 0, 0, 0xc0, 0x80],
            14 => [vec![0], f64::NAN.to_le_bytes().to_vec()].concat(),
            _ => seed.to_le_bytes().to_vec(),
        };
        match (seed >> 11) % 8 {
            0 => b.truncate((seed as usize) % b.len()),
            1 => b.push(seed as u8),
            2 => {
                let at = seed as usize % b.len();
                b[at] ^= (seed >> 32) as u8;
            }
            _ => {}
        }
        let want = Value::from_bytes(&b).ok().map(|v| v.to_bytes());
        let got = sample(&b).map(|v| v.to_bytes());
        assert_eq!(got, want, "input {i} {b:?}");
        accepted += want.is_some() as usize;
        checked += 1;
    }
    assert!(accepted > 0 && accepted < checked);
    std::fs::write(
        std::path::Path::new(&std::env::var("AH_ADAPTER").unwrap()).join("samples.txt"),
        format!("{checked} {accepted} {}", checked - accepted),
    )
    .unwrap();
}
