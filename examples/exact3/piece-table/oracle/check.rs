mod k {
    include!(env!("BINDINGS"));
}
use exact_piece_table as reference;
fn main() {
    let mut x = 4921u32;
    for i in 0..1000 {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        let dir = ["tests", "x", "a/tests/b", "testsx", ""][i % 5];
        let stem = ["tests", "x_tests", "a.test.x", "é", "", "a"][i % 6];
        let ext = ["rs", "c", "swift", "h", "java", "js", "ts", "mjs", "txt"][(x % 9) as usize];
        let name = format!("{dir}/{stem}.{ext}");
        assert_eq!(
            k::pt_counted(name.as_bytes()).unwrap(),
            reference::is_counted(&name),
            "{name}"
        );
    }
    println!("1000 classifications matched");
}
