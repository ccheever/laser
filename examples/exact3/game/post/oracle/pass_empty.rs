include!(concat!(env!("W"),"/abi/pass.rs"));
fn main() {
    assert!(!gp_pass(4, 0, true, true, false, true, true, false, false, false, &mut []).unwrap());
}
