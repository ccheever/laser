fn count(axes: &[u8], _: u32) -> u32 {
    let n = u32::try_from(crate::k::kh_tuples(axes).unwrap()).unwrap();
    let mut tuples = vec![0; n as usize];
    let used = crate::k::web_modes_control(axes, u32::MAX, &mut tuples).unwrap();
    assert!(tuples.into_iter().eq(0..n));
    u32::try_from(used).unwrap()
}

fn first_request(id: u32, unset: u32, _: u32) -> u32 {
    crate::k::web_mode_read(id, unset, 0).unwrap()
}
