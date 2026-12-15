// Allocate a zero-filled virtual extent. Touch only the GIF header and
// the four bytes at the start of each 64 KiB JPEG segment.
fn wide_cases() {
    let edge = usize::try_from(1u64 << 32).unwrap();
    let mut data = vec![0u8; edge + 11];
    data[..10].copy_from_slice(b"GIF89a\x0c\0\x22\0");
    let mut checked = 0;
    for len in [edge - 1, edge, edge + 1] {
        assert_eq!(packed(&data[..len]), decode_pair(&data[..len]), "GIF {len}");
        checked += 1;
    }
    data[..2].copy_from_slice(b"\xff\xd8");
    for i in (2..edge).step_by(65536) {
        data[i..i + 4].copy_from_slice(b"\xff\xe1\xff\xfe");
    }
    data[edge + 2..].copy_from_slice(b"\xff\xc0\x00\x07\x08\x00\x22\x00\x0c");
    for len in [edge - 1, edge, edge + 10, edge + 11] {
        assert_eq!(
            packed(&data[..len]),
            decode_pair(&data[..len]),
            "JPEG {len}"
        );
        checked += 1;
    }
    println!("{checked}");
}
