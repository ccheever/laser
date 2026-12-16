pub fn decode_video_tail(s: &[u8]) -> Option<VideoTail> {
    let words = crate::ah_k::ah_media_reserve(1, s.len().try_into().unwrap(), 0).unwrap();
    let mut dst = vec![0; words as usize];
    let n = crate::ah_k::ah_video_decode_video_tail(s, &mut dst).unwrap();
    if n == 0 {
        return None;
    }
    let mut it = dst[..n as usize].iter().copied();
    let whole = it.next()? != 0;
    let nr = it.next()?;
    let count = it.next()?;
    let removals = it.by_ref().take(nr as usize).collect();
    let mut upserts = Vec::with_capacity(count as usize);
    for _ in 0..count {
        let node = it.next()?;
        let flags = it.next()?;
        let fit = it.next()? as u8;
        let p = it.next()? as usize;
        let len = it.next()? as usize;
        let src = std::str::from_utf8(&s[p..p + len]).unwrap().to_owned();
        upserts.push(VideoTailRow {
            node,
            flags,
            fit,
            src,
        });
    }
    Some(VideoTail {
        whole,
        removals,
        upserts,
    })
}
