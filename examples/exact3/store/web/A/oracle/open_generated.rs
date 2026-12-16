    web::take_crc32_bytes();
    let expected = web::read_slots(b, store);
    let work = web::take_crc32_bytes();
    let mut full = [0; 207];
    let mut fields = [0; 707];
    let mut meter = [5];
    let status = k::sw_a_open_slots(b, store as u64, (store >> 64) as u64, 0,
        &mut full, &mut fields, &mut meter).unwrap();
    assert_eq!(meter[0], 5 + work, "charged {b:?}");
    assert_eq!(k::outcome(status).map(drop), actual);
    if let Ok(v) = &expected {
        assert_eq!(as_slot(&full[182..]), v.root);
        assert_eq!(full[..182], f);
        let loan = layout_loan(&v.layout);
        assert_eq!(loan, fields[..loan.len()]);
    }
