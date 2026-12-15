fn main() {
    let src = include_str!("fixture2.txt");
    let f = contract_syntax::parse(src).unwrap();
    let e = contract_syntax::inline::expand(&f).unwrap();
    let c = &f.components[0];
    let p = &c.properties[0];
    let caps = Default::default();
    let call = || contract_certify::certify_property(&f, &e, std::hint::black_box(c), p, &caps);
    let answer = call();
    println!("{answer:?}");
    let start = std::time::Instant::now();
    for _ in 0..1000 {
        assert_eq!(answer, call());
    }
    println!("{}", start.elapsed().as_nanos());
}
