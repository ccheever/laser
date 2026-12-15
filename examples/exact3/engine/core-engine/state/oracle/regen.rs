fn main() {
    let source = include_str!("../../core-link/tests/fixtures/state.contract");
    let bytes = contract::compile(source).unwrap().encode();
    let plan = exact_plan::Plan::decode(&bytes).unwrap();
    print!("{}", exact_core_link::emit(&plan).unwrap());
}
