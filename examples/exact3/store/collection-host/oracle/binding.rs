mod k {
    include!(env!("K_ADMISSION"));
}
fn main() {
    let mut dst = [0; 320];
    let r = k::ch_admit(b"native", &mut dst).unwrap();
    if r as u32 != 0 {
        eprintln!("{}", std::str::from_utf8(&dst[..(r >> 32) as usize]).unwrap());
        std::process::exit(1);
    }
}
