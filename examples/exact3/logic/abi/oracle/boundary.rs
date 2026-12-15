#![allow(dead_code, unused_imports)]
include!(env!("LABI_HEADER"));

fn main() {
    const MAX: usize = 1 << 24;
    let bytes = vec![0; MAX - 8];
    let mut dst = vec![0xff; MAX];
    assert_eq!(
        labi_simple(1, &bytes[..MAX - 9], &mut dst).unwrap(),
        MAX as u32
    );
    assert_eq!(&dst[..5], &[12, 0, 0, 0, 1]);
    assert_eq!(&dst[5..9], &((MAX - 9) as u32).to_le_bytes());
    assert_eq!(&dst[9..], &bytes[..MAX - 9]);
    assert_eq!(labi_simple(1, &bytes, &mut dst).unwrap(), 0);
    assert_eq!(
        labi_simple(1, &bytes[..MAX - 10], &mut []).unwrap(),
        (MAX - 1) as u32
    );
}
