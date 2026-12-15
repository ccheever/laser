include!(env!("PLAN_SCHEMA"));
fn main() {
    let input = std::fs::read("schema.bin").unwrap();
    let mut result = [0; 4096];
    let n = plan_write_check_code(&input, &mut result).unwrap();
    assert!(n > 0);
    std::fs::write("layout.bin", &result[..n as usize]).unwrap();
}
