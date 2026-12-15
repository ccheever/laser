fn diagnostic(code: u32, bits: u64, first: &str, second: &str) -> String {
    let render = |dst: &mut [u8]| {
        k::ao_diagnostic(code, bits, first.as_bytes(), second.as_bytes(), dst).unwrap()
    };
    let n = render(&mut []);
    assert_ne!(n, 0);
    let mut dst = vec![0; usize::try_from(n).unwrap()];
    assert_eq!(render(&mut dst), n);
    String::from_utf8(dst).unwrap()
}
