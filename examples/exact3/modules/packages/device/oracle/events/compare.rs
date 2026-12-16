fn check_events() -> usize {
    let mut c = [0, 0];
    let mut rows = [k::DevEvent::default(); 128];
    let mut seed = 0x76feed01u64;
    let mut dst = [0; 128];
    let mut steps = 0;
    let r = k::DevReading::default();
    assert!(matches!(
        k::dev_append(&mut c[..1], &mut rows, 0, &r, &mut dst),
        Err(k::LaserError::ContractViolation)
    ));
    let n = native::network_state_json(&NetworkSnapshot {
        connection: ConnectionKind::Unknown,
        is_internet_reachable: None,
        save_data: false,
        expensive: false,
    })
    .to_string()
    .len();
    let mut boundary = [0, 0];
    assert_eq!(
        k::dev_append(&mut boundary, &mut rows, 0, &r, &mut dst[..n]).unwrap(),
        n as u64
    );
    assert_eq!(boundary[1], 1);
    assert!(matches!(
        k::dev_shift(&mut [], true),
        Err(k::LaserError::ContractViolation)
    ));
    assert_eq!(k::dev_shift(&mut [0], true).unwrap(), 0);

    for i in 0..1_000_000 {
        let x = sample(&mut seed);
        use ConnectionKind as C;
        let v = NetworkSnapshot {
            connection: [C::Unknown, C::None, C::Wifi, C::Cellular, C::Ethernet][x as usize % 5],
            is_internet_reachable: [None, Some(false), Some(true)][i % 3],
            save_data: x & 1 != 0,
            expensive: x & 2 != 0,
        };
        let r = k::DevReading {
            connection: v.connection as u32,
            reachable: v.is_internet_reachable.map_or(0, |b| b as u32 + 1),
            save: v.save_data as u32,
            expensive: v.expensive as u32,
            ..Default::default()
        };
        let n = k::dev_append(&mut c, &mut rows, (i / 128) as u64, &r, &mut dst).unwrap() as usize;
        assert_eq!(c[1], (i + 1) as u64);
        let stored = rows[i % 128];
        assert_eq!(
            (stored.connection, stored.reachable, stored.save),
            (r.connection, r.reachable, r.save)
        );
        assert_eq!(
            &dst[..n],
            native::network_state_json(&v).to_string().as_bytes()
        );
        let mut ids = [1, x, 1];
        assert_eq!(k::dev_shift(&mut ids, false).unwrap(), x);
        assert_eq!(ids[0], 0);
        steps += 1;
    }
    steps
}
