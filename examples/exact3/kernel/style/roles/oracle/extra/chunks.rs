fn main() {
    // Multi-byte scalar straddles the writer's nominal 64 KiB split.
    let name = format!("A{}冬Big", "x".repeat(65534));
    let expected = format!("--exact-a{}冬-big", "x".repeat(65534));
    let mut output = Vec::new();
    let mut rest = name.as_str();
    while !rest.is_empty() {
        let (part, next) = rest.split_at(rest.floor_char_boundary(rest.len().min(65536)));
        let mut bytes = vec![0; 8 + 2 * part.len()];
        let n = ks_roles_property_chunk(
            part.as_bytes(),
            b'A',
            output.is_empty(),
            next.is_empty(),
            &mut bytes,
        )
        .unwrap();
        output.extend_from_slice(&bytes[..n as usize]);
        rest = next;
    }
    assert_eq!(output, expected.as_bytes());
    for i in 1..=5 {
        let native = format!("{}Color", "x".repeat(65536 - i));
        let (part, last) = native.as_bytes().split_at(65536);
        assert!(ks_roles_native_chunk(part, b"xxxxxx", b"Color", true, false).unwrap());
        if !last.is_empty() {
            assert!(ks_roles_native_chunk(last, b"xxxxxx", b"Color", false, true).unwrap());
        }
    }
}
