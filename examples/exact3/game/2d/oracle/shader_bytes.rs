use std::fs;
fn main() {
    for row in fs::read_to_string("shaders").unwrap().lines() {
        let w: Vec<u32> = row
            .split_whitespace()
            .skip(1)
            .map(|x| x.parse().unwrap())
            .collect();
        let (p, op) = (w[0], w[1]);
        let mut bytes = vec![0; 16384];
        let n = k::g2_shader(p, &mut bytes).unwrap();
        bytes.truncate(n as usize);
        if op != 0 {
            let mut dst = vec![0; 16384];
            let m = k::g2_patch(op, &bytes, &mut dst).unwrap();
            dst.truncate(m as usize);
            bytes = dst;
        }
        let name = format!("shader-{p}-{op}.wgsl");
        let expected = fs::read(&name).unwrap();
        if bytes != expected {
            fs::write(format!("k-{name}"), bytes).unwrap();
            panic!("byte mismatch for {name}");
        }
    }
}
