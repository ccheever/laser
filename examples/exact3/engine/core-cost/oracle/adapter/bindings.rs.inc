include!(concat!(env!("CC_WORK"), "/abi/library.rs"));
fn main() {
    for i in 0..7 {
        let mut stem = [0; 8];
        let word = cc_binding(i, &mut stem).unwrap();
        let name = std::str::from_utf8(&stem[..(word & 255) as usize]).unwrap();
        println!("{} {}", name, word >> 8);
    }
}
