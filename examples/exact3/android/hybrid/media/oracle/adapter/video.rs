pub fn decode_video_tail(s: &[u8]) -> Option<VideoTail> {
    let wide = s.len() > 65536;
    let dst = if wide {
        crate::ah_loan::paged(1, s, crate::ah_k::ah_media_window)?
    } else {
        let words = crate::ah_k::ah_media_reserve(1, s.len() as u32, 0).unwrap();
        let mut dst = vec![0; words as usize];
        let n = crate::ah_k::ah_video_decode_video_tail(s, &mut dst).unwrap();
        if n == 0 {
            return None;
        }
        dst.truncate(n as usize);
        dst
    };
    let mut it = dst.iter().copied();
    let whole = it.next()? != 0;
    let nr = it.next()?;
    let count = it.next()?;
    let removals = it.by_ref().take(nr as usize).collect();
    let mut upserts = Vec::with_capacity(count as usize);
    for _ in 0..count {
        let node = it.next()?;
        let flags = it.next()?;
        let fit = it.next()? as u8;
        let lo = it.next()?;
        let len = it.next()? as usize;
        let hi = if wide { it.next()? } else { 0 };
        let p = ((u64::from(hi) << 32) | u64::from(lo)) as usize;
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
