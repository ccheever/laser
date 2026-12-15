pub fn parse_reorder_drop_payload(raw: &str) -> Option<ReorderDropPayload> {
    let mut dst = [0; REORDER_DROP_MAX_PAYLOAD_BYTES];
    let mut ends = [0; 5];
    match scene_k::ffi::scene_parse_reorder_drop_payload(raw.as_bytes(), &mut dst, &mut ends) {
        Ok(0) | Err(scene_k::ffi::LaserError::OverflowTrap) => return None,
        Ok(1) => (),
        other => panic!("unexpected K status {other:?}"),
    }
    let string = |a:u32,b:u32| String::from_utf8(dst[a as usize..b as usize].to_vec()).unwrap();
    Some(ReorderDropPayload {
        item_key: string(0,ends[0]),
        before_key: (ends[4] != 0).then(|| string(ends[0],ends[1])),
        from_list_id: string(ends[1],ends[2]),
        to_list_id: string(ends[2],ends[3]),
    })
}
