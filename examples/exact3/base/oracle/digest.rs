use sha2::{Digest, Sha256, Sha384, Sha512};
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
            (base_sha384, Sha384::digest(&s).to_vec()),
            (base_sha512, Sha512::digest(&s).to_vec()),
        ] {
            let mut dst = [0x5a; 65];
            let size = expected.len();
            assert_eq!(f(&s, &mut dst[..size - 1]).unwrap(), 0);
            assert_eq!(dst, [0x5a; 65]);
            assert_eq!(f(&s, &mut dst).unwrap() as usize, size);
            assert_eq!(&dst[..size], expected);
            let mut exact = vec![0; size];
            assert_eq!(
                crypto_digest((size * 8) as u32, &s, &mut exact).unwrap() as usize,
                size
            );
            assert_eq!(exact, expected);
            assert!(dst[size..].iter().all(|&b| b == 0x5a));
        }
    }
    long_messages();
    println!("3072 digests, 3072 dispatch checks and 3072 short-buffer refusals");
}

// Exercise full compression and finalization just below, at and above
// the first carry out of the low 32 bits of the message length.
fn long_messages() {
    let data=vec![0u8;(1<<29)+1];
    let mut dst=[0;64];
    let mut count=0;
    for n in data.len()-2..=data.len() {
        let s=&data[..n];
        assert_eq!(base_sha256(s,&mut dst).unwrap(),32);
        assert_eq!(dst[..32], Sha256::digest(s)[..], "SHA256 {n}");
        assert_eq!(base_sha512(s,&mut dst).unwrap(),64);
        assert_eq!(dst[..], Sha512::digest(s)[..], "SHA512 {n}");
        count+=2;
    }
    println!("{count} long SHA-256/512 digests around 2^32 bits");
}
