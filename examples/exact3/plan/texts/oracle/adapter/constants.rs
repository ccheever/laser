mod k {
    include!(env!("PLAN_BINDINGS"));
}
fn main() {
    let mut data = [0; 64];
    println!(
        "pub const MAX_STRING:usize={};",
        k::plan_texts_max_string().unwrap()
    );
    let n = k::plan_texts_call(24, &[], &mut data).unwrap();
    let words = std::str::from_utf8(&data[..n as usize]).unwrap();
    println!("const CATEGORY_WORDS: &str={words:?};");
    let n = k::plan_texts_call(23, &[], &mut data).unwrap();
    println!("pub const MARKER: &[u8]=&{:?};", &data[..n as usize]);
}
