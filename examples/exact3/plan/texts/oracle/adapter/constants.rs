mod k {
    include!(env!("PLAN_BINDINGS"));
}
fn main() {
    let mut name = [0; 16];
    let names: Vec<_> = (0..6)
        .map(|c| {
            let n = k::plan_texts_call(12, &[c], &mut name).unwrap();
            std::str::from_utf8(&name[..n as usize]).unwrap().to_owned()
        })
        .collect();
    println!(
        "pub const MAX_STRING:usize={};",
        k::plan_texts_max_string().unwrap()
    );
    println!("const CATEGORY_NAMES: [&str; 6]={names:?};");
}
