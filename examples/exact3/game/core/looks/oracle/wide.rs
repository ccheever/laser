// Exercise the production ABI limit itself. A zero-filled allocation lets
// the OS share untouched pages. Only the final two bytes need writes.
fn wide_names() -> (usize, usize, u64) {
    use std::sync::OnceLock;
    static TEXT: OnceLock<String> = OnceLock::new();
    let width = u32::MAX as usize;
    let whole = TEXT.get_or_init(|| {
        let mut bytes = vec![0u8; width + 2];
        bytes[width..].copy_from_slice(b"xy");
        String::from_utf8(bytes).unwrap()
    }).as_str();
    let edge = &whole[..width];
    let held = &whole[..width + 1];
    let mut reference = Names::default();
    let mut native = borrowed::Names::default();
    reference.insert(held, usize::MAX);
    native.insert(held, usize::MAX);
    let mut count = 0;
    for key in [edge, whole, held] {
        assert_eq!(native.get(key), reference.get(key), "wide lookup length {}", key.len());
        assert_eq!(native.work(), reference.work());
        count += 1;
    }
    assert_eq!(native.remove(held), reference.remove(held));
    assert_eq!(native.work(), reference.work());
    assert_eq!(native.get(held), reference.get(held));
    (whole.len(), count, native.work()[0])
}
