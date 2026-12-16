// Negative controls at entries without a positive witness in the four suites.
mod k {
    include!(concat!(env!("OUT_DIR"), "/witness.rs"));
}

fn main() {
    let a = k::rc_batch_new(7, 9).unwrap();
    assert!(k::rc_batch_equal(&a, &a, 3, 3, 1, 1).unwrap());
    assert!(!k::rc_batch_equal(&a, &a, 3, 3, 1, 2).unwrap());
    assert_eq!(k::rc_batch_draws(true, true, &[0, 3, 8, 11]).unwrap(), 6);
    assert!(k::rc_blend_holds(true, false, false, false, true).unwrap());
    assert!(!k::rc_blend_holds(true, true, true, false, true).unwrap());
    let mut message = [0; 256];
    let n = k::rc_lit_message((64 << 32) | 177, &mut message).unwrap();
    assert!(message[..n as usize].starts_with(b"view 64 is asked lit"));
    assert!(k::rc_post_present(false, true, true, false).unwrap());
    assert!(!k::rc_post_present(true, true, true, true).unwrap());
}
