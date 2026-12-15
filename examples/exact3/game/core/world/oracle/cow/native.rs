#[path = "abi/driver.rs"]
mod k;
fn main() {
    let input = std::fs::read("cow.bin").unwrap();
    let mut memory = vec![0xabbaabba; 8192 * 20 + 128];
    let status = k::gc_cow_replay(&mut memory, &input).unwrap();
    assert_eq!(status, 0, "first divergent copy trace offset + 1");
    println!("Native matched the full copy trace");
}
