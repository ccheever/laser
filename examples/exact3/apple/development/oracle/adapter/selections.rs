#[derive(Default, Debug)]
pub(super) struct Work {
    pub bytes: usize,
    pub hashes: usize,
}

pub(super) fn bind(
    table: &[u8],
    old: &[u8],
    new: &[u8],
    excess: bool,
) -> Result<(Vec<u8>, Work), String> {
    let mut dst = vec![0; table.len()];
    let mut costs = [0; 2];
    match crate::ffi::dev_bind(table, old, new, excess, &mut dst, &mut costs).unwrap() {
        0 => Ok((
            dst,
            Work {
                bytes: costs[0] as usize,
                hashes: costs[1] as usize,
            },
        )),
        1 => Err(
            "development selections are corrupt or stale; rebuild the development bundle".into(),
        ),
        _ => unreachable!("destination sized to input"),
    }
}
