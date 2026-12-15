
#[test]
fn at_ci_stream_reference() {
    use std::io::Write;
    let mut out = fs::File::create(std::env::var_os("AT_CI_STREAM").unwrap()).unwrap();
    for len in [0, 1, 47, 48, 55, 56, 57, 63, 64, 65, 111, 112, 119, 120, 127, 128, 129, 257] {
        let bytes: Vec<_> = (0..len).map(|i| (73 * i + 31) as u8).collect();
        for framed in [false, true] {
            let mut hash = Sha256::new();
            hash.update(&bytes[..len / 2]);
            if framed {
                frame(&mut hash, &bytes[len / 2..]);
            } else {
                hash.update(&bytes[len / 2..]);
            }
            let digest: [u8; 32] = hash.finalize().into();
            write!(out, "{len}\t{framed}\t").unwrap();
            for byte in digest {
                write!(out, "{byte:02x}").unwrap();
            }
            writeln!(out).unwrap();
        }
    }
}
