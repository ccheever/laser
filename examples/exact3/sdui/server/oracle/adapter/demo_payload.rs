pub fn build_mortgage_x3wd() -> Vec<u8> {
    let mut dst = vec![0; 65536];
    let n = demo_ffi::ss_build_mortgage_x3wd(&mut dst).unwrap();
    assert_ne!(n, 0);
    dst.truncate(n as usize);
    dst
}
pub fn build_quiz_x3wd() -> Vec<u8> {
    let mut dst = vec![0; 65536];
    let n = demo_ffi::ss_build_quiz_x3wd(&mut dst).unwrap();
    assert_ne!(n, 0);
    dst.truncate(n as usize);
    dst
}
pub fn build_math_diagram_payload() -> Value {
    let mut dst = vec![0; 65536];
    let n = demo_ffi::ss_build_math_diagram_payload(&mut dst).unwrap();
    serde_json::from_slice(&dst[..n as usize]).unwrap()
}
