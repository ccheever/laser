include!("adapter/limits.rs");
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_boundary() {
        assert_eq!(width(0), 0);
        assert_eq!(width(u32::MAX as usize), u32::MAX);
        assert_eq!(low(0xffffffff_00000001), 1);
        assert_eq!(grow(0), 1);
        assert_eq!(grow(4096), 8192);
        assert_eq!(grow(1 << 31), u32::MAX);
        assert_eq!(grow(u32::MAX as usize - 1), u32::MAX);
    }
    #[test]
    #[should_panic(expected = "K refused a loan of u32::MAX elements")]
    fn refuse_after_the_largest_loan() {
        grow(u32::MAX as usize);
    }
    #[test]
    #[should_panic(expected = "length or count exceeds the K u32 range")]
    fn refuse_before_narrowing() {
        width(u32::MAX as usize + 1);
    }
}
