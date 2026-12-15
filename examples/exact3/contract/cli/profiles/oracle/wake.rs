// The assigned positive test-step script exercises the projection group's
// writer independently of the profile ABI. Keep the Rust packer unchanged.
#[path = "vendor/projection/store.rs"]
mod store;

fn main() {
    let input = include_str!(concat!(env!("TMPDIR"), "/wakelock.contract"));
    let tests = contract::tests(input).unwrap();
    let mut data = store::Store::default();
    let root = data.list(&tests);
    let expected = contract::tests_json(&tests);
    println!(
        "{}\t{:?}\t{:?}\t{:?}\t{:?}\t{:?}",
        root, data.bytes, data.edges, data.rows, data.cells, expected.as_bytes()
    );
}
