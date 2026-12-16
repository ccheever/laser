fn lo_string(mut write: impl FnMut(&mut [u8]) -> u64) -> Option<String> {
    let size = write(&mut []);
    if size == u64::MAX {
        return None;
    }
    let mut result = vec![0; u32::try_from(size).unwrap() as usize];
    assert_eq!(write(&mut result), size);
    Some(String::from_utf8(result).unwrap())
}

fn lo_build(check: &str) -> Option<String> {
    lo_string(|buf| lo_abi::lo_gate_build(check.as_bytes(), buf).unwrap())
}

fn lo_text(unit: &Unit) -> String {
    let prepare = unit.prepare.as_deref();
    lo_string(|buf| {
        lo_abi::lo_gate_text(
            prepare.is_some(),
            prepare.unwrap_or_default().as_bytes(),
            unit.check.as_bytes(),
            buf,
        ).unwrap()
    }).unwrap()
}
