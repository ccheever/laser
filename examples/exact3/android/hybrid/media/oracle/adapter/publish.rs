pub fn publish(tag: u32, x: &[u32], src: &[u8], buf: &mut Vec<u8>, live: &mut BTreeSet<u32>) {
    use crate::ah_k as k;
    let mut work = vec![0; 4 * x[6] as usize + x[11] as usize + 1];
    let mut dst = vec![0; 128];
    loop {
        let n = match tag {
            1 => k::ah_video_encode_video_tail(x, src, &mut work, &mut dst),
            2 => k::ah_vectors_encode_vector_tail(x, &mut work, &mut dst),
            _ => k::ah_transforms_encode_transform_tail(x, &mut work, &mut dst),
        }
        .unwrap();
        if n == u32::MAX - 1 {
            dst.resize(2 * dst.len(), 0);
            continue;
        }
        assert_ne!(n, u32::MAX);
        live.clear();
        for (i, bits) in work[..x[6] as usize].iter().enumerate() {
            if bits & 1 != 0 {
                live.insert(x[12 + i * 18]);
            }
        }
        buf.extend(&dst[..n as usize]);
        return;
    }
}
