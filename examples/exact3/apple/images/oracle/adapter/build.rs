mod k {
    include!(env!("AIM_ABI"));
}
mod export;
fn main() {
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    let mut value = String::new();
    let mut path = [0; 64];
    for step in 0.. {
        let op = k::aim_build_step(step, true, &mut path).unwrap();
        let name = std::str::from_utf8(&path[..(op >> 8) as usize]).unwrap();
        match op & 255 {
            0 => break,
            1 => println!("{name}"),
            2 => {
                value = export::exports(&std::fs::read_to_string(name).unwrap())
                    .expect("native image export generation")
            }
            3 => std::fs::write(out.join(name), &value).unwrap(),
            _ => panic!("build request refused"),
        }
    }
}
