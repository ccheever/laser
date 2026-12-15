pub fn lo_declared_compare() -> usize {
    let mut seed = 0xf2386b51;
    for i in 0..1_000_000 {
        let (catalog, path, answer) = lo_declared_sample(&mut seed, i);
        let n = std::cell::Cell::new(0);
        let prose = |_: &str| {
            n.set(n.get() + 1);
            answer
        };
        let expected = catalog.undeclared(path, &prose);
        let count = n.replace(0);
        let actual = lo_declared(&catalog, path, &prose);
        assert_eq!((actual, n.get()), (expected, count));
    }
    1_000_000
}
