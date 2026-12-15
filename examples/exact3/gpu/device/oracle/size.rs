include!(concat!(env!("S"), "/abi/device.rs"));
fn main() {
    let v = std::fs::read(concat!(env!("S"), "/vectors")).unwrap();
    let mut w = vec![0; 2_000_000];
    let mut buf = vec![0; 256];
    let mut p = 0;
    let mut count = 0;
    while p < v.len() {
        let u = |j| u32::from_le_bytes(v[p + j..p + j + 4].try_into().unwrap()) as usize;
        let end = p + 12 + u(4) + u(8);
        if u(0) == 3 && end - p > 10000 {
            let mut size = 4096;
            while ffi::gd_replay(&mut w[..size], &mut buf, &v[p..end]) != Ok(0) {
                size += 4096;
            }
            println!("{count} {size}");
        }
        count += 1;
        p = end;
    }
}
