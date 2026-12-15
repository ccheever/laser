    let nested: Vec<_> = spans.iter().map(|s| s.nested as u8).collect();
    let sizes: Vec<_> = spans.iter().map(|s| s.bytes as u64).collect();
    let mut error = [0; 4];
    match chunks::web_check_chunk_ratchets(chunk_utf8_bytes as u64, &nested, &sizes, &mut error).unwrap() {
        -4 if error[0]==0 => Err(ChunkRatchetError::UnHoistedNestedClosure {
            bytes: error[1] as usize, limit: error[3] as usize,
        }),
        -4 => Err(ChunkRatchetError::BodySpanRatioExceeded {
            nested_bytes: error[1] as usize, chunk_bytes: error[2] as usize, limit_percent: error[3] as usize,
        }),
        n => Ok(n.try_into().unwrap()),
    }
}
