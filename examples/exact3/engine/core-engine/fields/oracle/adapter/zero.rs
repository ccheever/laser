// Two target properties per operation, measured independently of user input.
// A set bit means the first operand wins the tie for that ordered pair.
mod fields_zero {
    use std::hint::black_box;

    pub(super) fn range() -> u32 {
        let (p,n) = (black_box(0.0_f64),black_box(-0.0_f64));
        (u32::from(p.max(n).is_sign_positive()) << 6)
            | (u32::from(n.max(p).is_sign_negative()) << 7)
    }

    pub(super) fn grid() -> u32 {
        let (p,n) = (black_box(0.0_f32),black_box(-0.0_f32));
        (u32::from(n.min(p).is_sign_negative()) << 4)
            | (u32::from(p.min(n).is_sign_positive()) << 5)
    }
}
