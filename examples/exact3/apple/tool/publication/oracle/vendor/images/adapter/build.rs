mod k {
    include!(env!("AIM_ABI"));
}
mod export;
// Give K the failed completion before restoring the original panic.
fn completed<T, E>(step: u32, result: Result<T, E>) -> Result<T, E> {
    if result.is_err() {
        assert_eq!(k::aim_build_step(step + 1, false, &mut []).unwrap(), 255);
    }
    result
}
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
                let source = completed(step, std::fs::read_to_string(name)).unwrap();
                value = completed(step, export::exports(&source))
                    .expect("native image export generation")
            }
            3 => completed(step, std::fs::write(out.join(name), &value)).unwrap(),
            _ => panic!("build request refused"),
        }
    }
}
