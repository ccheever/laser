#![allow(dead_code, unused_imports)]
include!(env!("LABI_HEADER"));

fn span(start: u32, size: u32) -> u64 {
    (start as u64) | ((size as u64) << 32)
}

fn main() {
    const MAX: usize = 1 << 24;
    let bytes = vec![b'a'; MAX];
    let mut dst = vec![0xff; MAX];
    assert_eq!(
        labi_simple(1, &bytes[..MAX - 9], &mut dst).unwrap(),
        MAX as u32
    );
    assert_eq!(&dst[..5], &[12, 0, 0, 0, 1]);
    assert_eq!(&dst[5..9], &((MAX - 9) as u32).to_le_bytes());
    assert_eq!(&dst[9..], &bytes[..MAX - 9]);
    assert_eq!(labi_simple(1, &bytes[..MAX - 8], &mut dst).unwrap(), 0);
    assert_eq!(
        labi_simple(1, &bytes[..MAX - 10], &mut []).unwrap(),
        (MAX - 1) as u32
    );

    // encode.lsrk:272 — mode 2 enforces 16 MiB message limit; modes 7 and 8 do not.
    let fit = labi_encode(2, &[span(0, (MAX - 13) as u32), span(0, 0)], &bytes, &mut []).unwrap();
    assert_eq!(fit >> 32, 0);
    assert_eq!(fit as u32, MAX as u32);
    let over = labi_encode(2, &[span(0, (MAX - 12) as u32), span(0, 0)], &bytes, &mut []).unwrap();
    assert_eq!(over >> 32, 20);
    let m7 = labi_encode(7, &[0, span(0, MAX as u32)], &bytes, &mut []).unwrap();
    assert_eq!(m7 >> 32, 0);
    assert_eq!(m7 as u32, (MAX + 1) as u32);
    let m8 = labi_encode(8, &[2, span(0, MAX as u32)], &bytes, &mut []).unwrap();
    assert_eq!(m8 >> 32, 0);
    assert_eq!(m8 as u32, (MAX + 5) as u32);

    // decode.lsrk:5 — labi_decode rejects inputs exceeding 16 MiB with code 20.
    let mut fields = [0u64; 8];
    let over_dec = labi_decode(9, &vec![0u8; MAX + 1], &[], &[], &mut fields).unwrap();
    assert_eq!(over_dec >> 32, 20);
}
