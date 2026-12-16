// K detects the carry. The native u32 increment follows this compilation's
// overflow policy, independently of debug assertions.
fn apply_carry(carry: u64) {
    let _ = u32::MAX + u32::try_from(carry).unwrap();
}
