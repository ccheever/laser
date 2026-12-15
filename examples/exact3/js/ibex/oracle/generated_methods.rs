#[test]
fn generated_methods() {
    use exact_grants::HttpMethod;
    let mut rng = Rng(0xbba5_1739_a629_0251);
    let mut accepted = 0;
    for i in 0..N {
        let mut token = HttpMethod::ALL[rng.n(7)].as_str().as_bytes().to_vec();
        for c in &mut token {
            if rng.word() & 1 == 0 {
                c.make_ascii_lowercase()
            }
        }
        let index = rng.n(token.len());
        match i % 6 {
            0 => token[index] = rng.n(128) as u8,
            1 => token.truncate(index),
            2 => token.extend_from_slice("ſ".as_bytes()),
            3 => token.push(0),
            _ => {}
        }
        let word = std::str::from_utf8(&token).unwrap();
        let expected = HttpMethod::parse(word).map_or(0, |method| method as u32 + 1);
        assert_eq!(
            k::ibx_method(&token).unwrap(),
            expected,
            "method {i} {word:?}"
        );
        accepted += usize::from(expected != 0);
    }
    report("method", accepted, N - accepted);
}
