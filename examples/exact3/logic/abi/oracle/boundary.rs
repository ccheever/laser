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

    // encode.lsrk:108,165 — a descriptor refused after more than 16 MiB of
    // measured output keeps its own error (57), not the size error (20).
    const ABSENT: u64 = u64::MAX;
    let (a, big, bad) = (span(0, 1), span(0, MAX as u32), span(MAX as u32 + 1, 1));
    let effects = [
        0, 0, 0, 3, a, big, 0, bad, ABSENT, 0, a, ABSENT, 0, 0, ABSENT, ABSENT, 0, a,
    ];
    assert_eq!(labi_encode(4, &effects, &bytes, &mut []).unwrap() >> 32, 57);
    let overlay = [
        a, a, big, 3, 1, a, a, a, ABSENT, 0, 2, bad, a, a, ABSENT, 0, 3, a, a, a, ABSENT, 0,
    ];
    assert_eq!(labi_encode(9, &overlay, &bytes, &mut []).unwrap() >> 32, 57);

    // write.lsrk:263 — a canvas capture whose media span lies outside the
    // loan, answered after more than 16 MiB of reply, keeps error 57.
    let mut canvas = b"GET".to_vec();
    canvas.extend(vec![b'a'; MAX]);
    let (get, a3, big3, empty) = (span(0, 3), span(3, 1), span(3, MAX as u32), span(0, 0));
    let outside = span(canvas.len() as u32 + 1, 1);
    let later = [
        ABSENT, 0, ABSENT, 3, a3, a3, outside, 0, 0, ABSENT, get, empty, empty, 0, 0, 0, 0,
        ABSENT, ABSENT, 0, 0, 0, 0, 0, 0, ABSENT, ABSENT, 0, 0, 0, 0,
    ];
    let mut reply = vec![0, 0, 0, 1, a3, big3, 0, 0, ABSENT, ABSENT, 1];
    reply.extend(later);
    assert_eq!(labi_encode(4, &reply, &canvas, &mut []).unwrap() >> 32, 57);

    // decode.lsrk:5 — labi_decode rejects inputs exceeding 16 MiB with code 20.
    let mut fields = [0u64; 8];
    let over_dec = labi_decode(9, &vec![0u8; MAX + 1], &[], &[], &mut fields).unwrap();
    assert_eq!(over_dec >> 32, 20);
}
