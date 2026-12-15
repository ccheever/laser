#[allow(dead_code, unused_imports)]
mod k {
    include!(env!("SAVES_ABI"));
}
fn main() {
    let mut dst = [0; 32];
    println!("[");
    for i in 0..3 {
        let n = k::gc_saves_label(i, &mut dst).unwrap();
        println!("{:?},", std::str::from_utf8(&dst[..n as usize]).unwrap());
    }
    println!("]");
}
