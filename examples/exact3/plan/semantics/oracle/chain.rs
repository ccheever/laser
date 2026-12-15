include!("semabi/sem.rs");
fn main() {
    let data = std::fs::read("chain.bin").unwrap();
    let expected = std::fs::read_to_string("chain.txt")
        .unwrap()
        .parse::<u64>()
        .unwrap();
    assert_eq!(
        ffi::plan_semantics_component_call(&data, 0, 0).unwrap(),
        expected
    );
}
