include!("fixture.inc");
fn main() {
    let (f, e, p) = read_only_plan_with_injected_store();
    let answer = validate_plan(&f, &e, &p);
    println!("{answer:?}");
    let now = std::time::Instant::now();
    for _ in 0..10000 {
        assert_eq!(answer, validate_plan(&f, &e, std::hint::black_box(&p)));
    }
    println!("{}", now.elapsed().as_nanos());
}
