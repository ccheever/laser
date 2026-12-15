fn payload(
    sequence: u64,
    kernel: bool,
    plan: usize,
    ibc: usize,
    rest: &[u8],
) -> Result<(Option<Vec<u8>>, Option<Vec<u8>>), String> {
    let mut dst = vec![0; rest.len()];
    let mut n = [0; 2];
    let status = crate::tui_abi::ffi::tui_build_payload(
        sequence,
        rest.len().try_into().unwrap(),
        kernel,
        plan as u64,
        ibc as u64,
        rest,
        &mut n,
        &mut dst,
    )
    .unwrap();
    let mask = match status {
        1..=4 => status - 1,
        5 => return Err("bundle payload truncated".into()),
        6 => return Err("kernel override payload truncated".into()),
        7 => panic!("attempt to add with overflow"),
        _ => panic!("control payload storage exhausted"),
    };
    let p = n[0] as usize;
    let end = p + n[1] as usize;
    dst.truncate(end);
    let bytes = (mask & 2 != 0).then(|| dst.split_off(p));
    Ok(((mask & 1 != 0).then_some(dst), bytes))
}
