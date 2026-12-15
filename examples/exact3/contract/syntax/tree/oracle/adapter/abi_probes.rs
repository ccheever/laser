#[cfg(test)]
mod tree_probe_abi {
    #[test]
    fn packed_selection() {
        assert_eq!(
            tree_ffi::cs_suggestion(b"abc", b"abcABC", &[3, 6]).unwrap(),
            1
        );
    }

    #[test]
    fn full_parent_width() {
        for value in [0, u32::MAX as usize, 1usize << 32, usize::MAX] {
            assert_eq!(crate::tree_transfer::check_parent_width(value), value);
        }
    }
}
