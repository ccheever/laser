// Two target properties per operation, measured independently of user input.
// Keep the ordered pairs in separate calls. An optimizer can otherwise
// reuse the answer for a swapped pair, including the sign bit.
mod fields_zero {
    use std::hint::black_box;

    #[inline(never)]
    fn max(x: f64, y: f64) -> u64 {
        x.max(y).to_bits()
    }

    #[inline(never)]
    fn min(x: f32, y: f32) -> u32 {
        x.min(y).to_bits()
    }

    // Set a bit when the first operand wins on this ordered pair.
    pub(super) fn range() -> u32 {
        (u32::from(max(black_box(0.),black_box(-0.)) == 0) << 6)
            | (u32::from(max(black_box(-0.),black_box(0.)) != 0) << 7)
    }

    pub(super) fn grid() -> u32 {
        (u32::from(min(black_box(-0.),black_box(0.)) != 0) << 4)
            | (u32::from(min(black_box(0.),black_box(-0.)) == 0) << 5)
    }
}
