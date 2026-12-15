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
        1 => {
            let mut bytes = vec![0; crate::ffi::dev_bind_error(&mut []).unwrap() as usize];
            assert_eq!(crate::ffi::dev_bind_error(&mut bytes).unwrap() as usize, bytes.len());
            Err(String::from_utf8(bytes).unwrap())
        }
        _ => unreachable!("destination sized to input"),
    }
}
