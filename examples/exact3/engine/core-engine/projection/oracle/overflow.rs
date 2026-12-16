// The engine cannot construct this weight pair. Test the raw helper
// with overflow checks selected independently of debug assertions.
mod k {
    include!("abi/weight.rs");
}
fn main() {
    let places = [Some(0), Some(1)];
    let weights = [u64::MAX, 1];
    let overflow = std::env::args().nth(1).unwrap() == "yes";
    let result = std::panic::catch_unwind(|| heaviest_increasing(&places, |i| weights[i], 2));
    assert_eq!(result.is_err(), overflow);
    let mut keep = [3; 2];
    let code = k::ce_projection_weight_probe(overflow, &[1, 2], &weights, &mut keep).unwrap();
    if overflow {
        assert_eq!(code, 2);
        assert_eq!(keep, [3, 3]);
        let payload = result.unwrap_err();
        let reason = payload.downcast_ref::<&str>().copied().unwrap_or_default();
        assert!(reason.contains("add with overflow"), "{reason}");
        println!("Rust panicked before returning marks. K refused with untouched output.");
    } else {
        let expected = result.unwrap();
        assert_eq!(code, 0, "optimized Rust returns {expected:?}");
        assert_eq!(keep, [expected[0] as u8, expected[1] as u8]);
        println!("Rust and K returned {keep:?}");
    }
}
