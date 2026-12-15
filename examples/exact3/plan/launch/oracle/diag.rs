include!(env!("DIAG_BINDINGS"));
use std::fs;
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let data = fs::read(&args[1]).unwrap();
    let expect = fs::read(&args[2]).unwrap();
    let mut out = vec![0u8; 1 << 22];
    let n = plan_launch_diag(&data, 0, &mut out).unwrap();
    if n >= 4026531840 { println!("status {n}"); return; }
    let out = &out[..n as usize];
    let v: Vec<u32> = out[..32].chunks(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect();
    let e: Vec<u32> = expect[..32].chunks(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect();
    println!("visits K {v:?}\nvisits R {e:?}");
    let (a, b) = (String::from_utf8_lossy(&out[32..]), String::from_utf8_lossy(&expect[32..]));
    if a == b { println!("debug equal"); } else { println!("K: {a}\nR: {b}"); }
}
