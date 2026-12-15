mod rotations { include!("audit_rotations.rs"); }
fn emit(tag:&str,bytes:&[u8],_:usize) {
    assert_eq!(tag,"rotations");
    assert_eq!(bytes,include_bytes!("audit_rotations.bin"));
}
#[test]
fn rotation_words_match_stock() {
    rotations::record();
}
#[test]
fn reject_excess_turns() {
    let s=crate::Spring::new(0.,f32::MAX,0.,1.);
    assert!(s.check(1).is_err());
}
