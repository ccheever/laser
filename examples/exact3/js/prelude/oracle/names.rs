include!(env!("BINDINGS"));
fn main() {
    let names: [String; 4] = std::array::from_fn(|i| {
        let mut b = [0; 9];
        let n = ffi::jp_global(i as u32, &mut b).unwrap();
        String::from_utf8(b[..n as usize].to_vec()).unwrap()
    });
    println!("pub const FORBIDDEN_GLOBALS: [&str;4]={names:?};");
}
