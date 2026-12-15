// Standalone comparator input. Link once per library with the same dependencies.
fn main() {
    let result = exact_static_web::build(&exact_static_web::Build {
        app: std::env::args().nth(1).unwrap().into(),
        out: std::env::args().nth(2).unwrap().into(),
        development: false,
        fragment: None,
    });
    assert_eq!(result.exit_code, 0, "{:?}", result.findings);
}
