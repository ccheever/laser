// The sole consumer inside a Rust const context is css_sheet's GROUPS.
// Generate its names by calling the same K library as the runtime path.
mod k {
    include!(env!("BINDINGS"));
}
fn main() {
    println!("pub(crate) mod constants {{ use super::StyleId; pub(crate) const fn css_name(id:StyleId)->&'static str {{ match id as u32 {{");
    let mut dst = [0; 128];
    for id in 0..256 {
        let n = k::web_styles_css_name(id, &mut dst).unwrap();
        if n == -3 {
            continue;
        }
        let name = std::str::from_utf8(&dst[..n as usize]).unwrap();
        println!("{id} => {name:?},");
    }
    println!("_=>panic!(\"a printed style row needs a CSS name in STYLE_NAMES\") }} }} }}");
}
