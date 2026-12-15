#[test]
fn generated_name_table() {
    use std::collections::BTreeMap;
    let mut rng = Rng(0x1215_0000_0000_0017);
    let mut stock = BTreeMap::new();
    let mut table = crate::ibx_names::Names::default();
    let mut hits = 0;
    for i in 0..N {
        let word = rng.n(128);
        let key = match word {
            0 => String::new(),
            1 => "a".into(),
            2 => "a\0".into(),
            3 => "a\0z".into(),
            4 => "🚲".into(),
            w => format!("local/β#{}", w),
        };
        if i % 256 == 0 {
            assert!(table.keys().eq(stock.keys().map(String::as_str)));
            stock.clear();
            table = Default::default();
        }
        let expected = stock.get(&key);
        assert_eq!(table.get(&key), expected, "op {i} key {key:?}");
        hits += usize::from(expected.is_some());
        if i % 3 != 0 {
            table.insert(key.clone(), i).unwrap();
            stock.insert(key, i);
        }
    }
    assert!(table.keys().eq(stock.keys().map(String::as_str)));
    report("name_table", hits, N - hits);
}

#[test]
fn generated_location_field() {
    let mut rng = Rng(0x1215_0000_0000_67ab);
    let mut hits = 0;
    for i in 0..N {
        let mut field = b"location".to_vec();
        for b in &mut field {
            if rng.word() & 1 != 0 {
                b.make_ascii_uppercase()
            }
        }
        let j = rng.n(8);
        match i % 5 {
            0 => field[j] = (rng.word() & 127) as u8,
            1 => field.truncate(j),
            2 => field.extend_from_slice("ſ".as_bytes()),
            3 => field.push(0),
            _ => {}
        }
        let name = std::str::from_utf8(&field).unwrap();
        let expected = crate::capsec_carriers::ibx_has_location(name);
        assert_eq!(
            k::ibx_location(&field).unwrap(),
            expected,
            "location {i} {field:?}"
        );
        hits += usize::from(expected);
    }
    report("location", hits, N - hits);
}
