// Probe the target once per call, independent of any engine clock values.
// LLVM may implement a zero tie by selecting the right operand or by sign.
fn ce_ordered_max() -> bool {
    let (a,b) = core::hint::black_box((0.0_f64, -0.0));
    a.max(b).is_sign_positive()
}
fn ce_ordered_min() -> bool {
    let (a,b) = core::hint::black_box((-0.0_f64, 0.0));
    a.min(b).is_sign_negative()
}
