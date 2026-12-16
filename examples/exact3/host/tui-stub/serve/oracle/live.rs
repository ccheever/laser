fn main() {
    let trace = stock::queue_trace();
    assert_eq!(trace, adapted::queue_trace());
    let a = stock::inspect();
    let b = adapted::inspect();
    assert_eq!(a, b);
    assert_eq!(
        stock::extract("http://LOCAL/x"),
        adapted::extract("http://LOCAL/x")
    );
    let mut count = 0;
    let many = std::env::args().nth(1).is_some();
    let mut x = 0x8c4123f4368u64;
    let mut next = || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x
    };
    let keys = [
        "",
        "\0",
        "http://",
        "HTTPS://x.y",
        "80",
        "/",
        "example",
        "Λ",
        " :443\t",
        "localhost",
        "[::1]",
        "http://localhost:80",
        "\u{3000}",
    ];
    for i in 0..if many { 1_000_000 } else { 64 } {
        let mut name = String::new();
        for _ in 0..next() % 6 {
            name.push_str(keys[next() as usize % keys.len()])
        }
        name.push(char::from_u32((next() % 0x110000) as u32).unwrap_or('λ'));
        let origin = format!("https://{name}/ ");
        let origins = [
            origin.clone(),
            name.clone(),
            String::from(" https://test/a/ "),
        ];
        let hosts = [name.clone(), " TEST:9\t".into()];
        let addr = std::net::SocketAddr::new(
            if i % 2 == 0 {
                std::net::Ipv6Addr::LOCALHOST.into()
            } else {
                std::net::Ipv4Addr::LOCALHOST.into()
            },
            match i % 8 {
                0 => 0,
                1 => 80,
                2 => 443,
                3 => 65535,
                _ => next() as u16,
            },
        );
        let queries = [
            None,
            Some(name.as_str()),
            Some(origin.as_str()),
            Some("test"),
            Some("test:9"),
            Some("localhost"),
            Some("http://localhost:80"),
            Some("example"),
            Some("::1:443"),
            Some("http://[::1]:443"),
            Some("http://example:0"),
            Some("LOCALHOST:65535"),
            Some("other"),
        ];
        let allow = i % 17 == 0;
        let a = stock::policy(addr, allow, &origins, &hosts, &queries);
        let b = adapted::policy(addr, allow, &origins, &hosts, &queries);
        assert_eq!(a, b, "{addr:?} {name:?}");
        assert_eq!(
            stock::extract(&origin),
            adapted::extract(&origin),
            "{origin:?}"
        );
        check_payload(i, next());
        count += 1;
    }
    println!("{} {}", a.len() + trace.len(), count);
}
