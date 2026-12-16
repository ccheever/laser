pub fn decode_vector_tail(s: &[u8]) -> Option<VectorTail> {
    let wide = s.len() > 65536;
    let dst = if wide {
        crate::ah_loan::paged(2, s, crate::ah_k::ah_media_window)?
    } else {
        let words = crate::ah_k::ah_media_reserve(1, s.len() as u32, 0).unwrap();
        let mut dst = vec![0; words as usize];
        let n = crate::ah_k::ah_vectors_decode_vector_tail(s, &mut dst).unwrap();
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
        let site = it.next()?;
        let flags = it.next()? as u8;
        let current_argb = it.next()?;
        let n = it.next()?;
        let mut overrides = Vec::with_capacity(n as usize);
        for _ in 0..n {
            overrides.push(VectorPartOverride {
                rel_site: it.next()?,
                flags: it.next()? as u8,
                fill_argb: it.next()?,
                stroke_argb: it.next()?,
                current_argb: it.next()?,
            });
        }
        upserts.push(VectorTailRow {
            node,
            site,
            flags,
            current_argb,
            overrides,
        });
    }
    Some(VectorTail {
        whole,
        removals,
        upserts,
    })
}
