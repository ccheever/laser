include!("adapter/limits.rs");
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_boundary() {
        assert_eq!(width(0), 0);
        assert_eq!(width(u32::MAX as usize), u32::MAX);
        assert_eq!(low(0xffffffff_00000001), 1);
    }
    #[test]
    #[should_panic(expected = "length or count exceeds the K u32 range")]
    fn refuse_before_narrowing() {
        width(u32::MAX as usize + 1);
    }
}
