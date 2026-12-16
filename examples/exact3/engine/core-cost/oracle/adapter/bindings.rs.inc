include!(concat!(env!("CC_WORK"), "/abi/library.rs"));
fn main() {
    for i in 0..7 {
        let mut stem = [0; 8];
        let word = cc_binding(i, &mut stem).unwrap();
        let name = std::str::from_utf8(&stem[..(word & 255) as usize]).unwrap();
        println!("{} {}", name, word >> 8);
        let mut dst=[0;64];
        let n=cc_subject_name(true,i,&mut dst).unwrap();
        println!("{}",std::str::from_utf8(&dst[..n as usize]).unwrap().strip_prefix("notes-").unwrap());
    }
}
