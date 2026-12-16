    let mut pairs = ranges.iter().flat_map(|r| [r.offset,r.length]).collect::<Vec<_>>();
    let used = crate::ffi::gb_compact(&source.bytes, &mut pairs, &mut frame.bytes).unwrap();
    match used >> 32 {
        0 => frame.bytes.truncate(used as usize),
        1 => return Err("byte range outside arena; fix: append bytes before naming them".into()),
        _ => return Err("out of storage".into()),
    }
    for (range, pair) in ranges.into_iter().zip(pairs.chunks_exact(2)) {
        range.offset = pair[0];
    }
