pub fn publish(tag: u32, x: &[u32], src: &[u8], buf: &mut Vec<u8>, live: &mut Live) {
    use crate::ah_k as k;
    let mut work = vec![0; k::ah_media_reserve(2, x[6], x[11]).unwrap() as usize];
    let mut dst = vec![0; k::ah_media_reserve(3, 0, 0).unwrap() as usize];
    loop {
        let n = match tag {
            1 => k::ah_video_encode_video_tail(x, src, &mut work, &mut dst),
            2 => k::ah_vectors_encode_vector_tail(x, &mut work, &mut dst),
            _ => k::ah_transforms_encode_transform_tail(x, &mut work, &mut dst),
        }
        .unwrap();
        if n == u32::MAX - 1 {
            let size = k::ah_media_reserve(3, dst.len() as u32, 0).unwrap() as usize;
            assert!(size > dst.len());
            dst.resize(size, 0);
            continue;
        }
        assert_ne!(n, u32::MAX);
        let count = x[6] as usize;
        let ids: Vec<_> = x[12..]
            .chunks_exact(18)
            .take(count)
            .map(|row| row[0])
            .collect();
        live.publish(&ids, &work[..count]);
        buf.extend(&dst[..n as usize]);
        return;
    }
}
