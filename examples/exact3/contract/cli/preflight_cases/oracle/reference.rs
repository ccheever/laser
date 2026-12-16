fn fields(data: &[u8], start: u32) -> Option<([&[u8]; 5], u32)> {
    let mut at = start as usize;
    let mut fields = [&[][..]; 5];
    for field in &mut fields {
        let size = u32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?) as usize;
        at += 4;
        *field = data.get(at..at + size)?;
        at += size;
    }
    Some((fields, at.try_into().ok()?))
}

pub fn rust(data: &[u8], offsets: &mut [u32], dst: &mut [u32]) -> i64 {
    let mut start = 0;
    let mut n = 0;
    while (start as usize) < data.len() {
        if n == offsets.len() || n == dst.len() {
            return -1;
        }
        offsets[n] = start;
        let Some((_, end)) = fields(data, start) else {
            return -2;
        };
        start = end;
        n += 1;
    }
    let key = |&i: &u32| fields(data, offsets[i as usize]).unwrap().0;
    for (i, v) in dst[..n].iter_mut().enumerate() {
        *v = u32::try_from(i).unwrap();
    }
    dst[..n].sort_unstable_by_key(|i| (key(i), *i));
    let mut kept = 0;
    for i in 0..n {
        if kept == 0 || key(&dst[i]) != key(&dst[kept - 1]) {
            dst[kept] = dst[i];
            kept += 1;
        }
    }
    i64::try_from(kept).unwrap()
}
