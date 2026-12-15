mod k {
    include!(env!("K_ABI"));
}
fn main() {
    let mut source = vec![0; 65536];
    let n = k::cal_source(2, &mut source).unwrap();
    assert_ne!(n, 0);
    std::fs::write("adapter.contract", &source[..n as usize]).unwrap();
}
