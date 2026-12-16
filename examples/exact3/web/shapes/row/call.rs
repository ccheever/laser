pub fn project(paths: &[u32], bytes: &[u8]) -> Vec<u8> {
    let mut out = vec![0; bytes.len() + 64];
    loop {
        let n = k::web_shapes_project(paths, bytes, &mut out).unwrap();
        if n == -1 {
            let next = (out.len() * 2).min(u32::MAX as usize);
            assert!(next > out.len());
            out.resize(next, 0);
            continue;
        }
        if n == -2 {
            return b"ERow Markdown needs a decodable plan value".to_vec();
        }
        out.truncate(usize::try_from(n).expect("invalid plan value or projection buffers"));
        return out;
    }
}
