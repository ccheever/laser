include!("abi/controls.rs");
fn parse(s: &str) -> Vec<u8> {
    s.as_bytes()
        .chunks_exact(2)
        .map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(), 16).unwrap())
        .collect()
}
fn main() {
    let mut errors = 0;
    let mut rows = 0;
    for (i, line) in std::fs::read_to_string(std::env::args().nth(1).unwrap())
        .unwrap()
        .lines()
        .enumerate()
    {
        let mut fields = line.split('\t');
        let op = fields.next().unwrap().parse().unwrap();
        let q = parse(fields.next().unwrap());
        let want = parse(fields.next().unwrap());
        let mut dst = vec![0; want.len() + 2048];
        let n = ffi::cl_controls_run(op, &q, &mut dst).unwrap();
        dst.truncate(n as usize);
        if want != dst || n as usize != want.len() {
            if errors < 12 {
                println!(
                    "{i} op {op} expected {:?} got {:?}",
                    String::from_utf8_lossy(&want),
                    String::from_utf8_lossy(&dst)
                );
            }
            errors += 1;
        }
        rows += 1;
    }
    println!("{rows} compared, {errors} errors");
    assert_eq!(errors, 0);
}
