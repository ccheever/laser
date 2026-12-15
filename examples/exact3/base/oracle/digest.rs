use sha2::{Digest, Sha256, Sha512};
fn main() {
    let mut g = Seed(87482049);
    for i in 0..1024 {
        let n = if i < 256 { i } else { g.next() as usize % 8193 };
        let s = g.bytes(n);
        for (f, expected) in [
            (
                base_sha256 as fn(&[u8], &mut [u8]) -> Result<u32, LaserError>,
                Sha256::digest(&s).to_vec(),
            ),
            (base_sha512, Sha512::digest(&s).to_vec()),
        ] {
            let mut dst = [0x5a; 65];
            let size = expected.len();
            assert_eq!(f(&s, &mut dst[..size - 1]).unwrap(), 0);
            assert_eq!(dst, [0x5a; 65]);
            assert_eq!(f(&s, &mut dst).unwrap() as usize, size);
            assert_eq!(&dst[..size], expected);
            assert!(dst[size..].iter().all(|&b| b == 0x5a));
        }
    }
    println!("2048 digests and 2048 short-buffer refusals");
}
