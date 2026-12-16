fn cap_cases() {
    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b|format!("{b:02x}")).collect()
    }
    use exact_game_drift::{start, Args, Drift};
    // TWINS
    let made = Sim::new::<Twins>(Args::default(), 0, Identity::default()).err().unwrap();
    let loaded = Sim::load::<Twins>(&start(Args::default()).save()).err().unwrap();
    println!("twins {} {}", hex(made.to_string().as_bytes()), hex(loaded.to_string().as_bytes()));
    let mut dst = data::Writer::new();
    Double { count: 0x1122334455667788 }.save(&mut dst);
    let mut raw = dst.into_bytes();
    raw.push(42);
    for n in 0..=raw.len() {
        let mut detached = Double { count: 77 };
        let mut r = data::Reader::new(&raw[..n]);
        let (status, at) = match detached.load(&mut r).and_then(|_| r.finish()) {
            Ok(()) => (0, n),
            Err(data::DecodeError::End { at }) => (1, at),
            Err(data::DecodeError::Invalid { at, .. }) => (2, at),
            other => panic!("{other:?}"),
        };
        println!("cap {} {} {status} {at} {}", hex(&raw[..8]), n, detached.count);
    }
}
