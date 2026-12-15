// Adapter-specific boundary. Asking the pin to materialize 4 GiB is unnecessary.
use exact_num::Fixed;
use std::fmt::Write;

#[test]
fn unrepresentable_buffer() {
    let mut out = String::new();
    for precision in [u32::MAX as usize, u32::MAX as usize + 1] {
        assert!(write!(&mut out, "{}", Fixed(1., precision)).is_err());
        assert!(out.is_empty());
    }
}
