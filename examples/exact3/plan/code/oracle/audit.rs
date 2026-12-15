// Additional integration target in the scratch tree only.
#[path = "code_vectors/vectors.rs"]
mod vectors;

#[test]
fn runtime_answers() {
    std::env::set_current_dir(std::env::var_os("PLAN_ANSWERS").unwrap()).unwrap();
    vectors::main();
}

#[test]
fn refusals() {
    vectors::refusals();
}
