mod k {
    include!(env!("BINDINGS"));
}
const fn edge() -> u32 {
    k::web_styles_name_index(0).unwrap()
}
const GROUP: u32 = edge();
fn main() {
    println!("{GROUP}");
}
