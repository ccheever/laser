patch('encoding.rs',{
'fn encode_id(':'''    let v = laser_k::idp_encode_id(id).unwrap();
    match v >> 32 {
        0 => Ok((v as u32).to_le_bytes()),
        1 => Err(IdError::ZeroId),
        2 => Err(IdError::IdOverflow(v as u32)),
        _ => unreachable!(),
    }''',
'fn decode_id(':'''    let v = laser_k::idp_decode_id(u32::from_le_bytes(rgba)).unwrap();
    match v >> 32 {
        0 => Ok((v != 0).then_some(v as u32)),
        3 => Err(IdError::CorruptBackgroundAlpha),
        4 => Err(IdError::CorruptAlpha { id: v as u32 & 0xffffff, alpha: (v >> 24) as u8 }),
        5 => Err(IdError::WhiteSentinel),
        _ => unreachable!(),
    }'''})
