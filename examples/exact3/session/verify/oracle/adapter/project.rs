pub fn projected(mut bytes: Vec<u8>, key: Option<&[u8]>, force: bool) -> (Vec<u8>, [u8; 32]) {
    let data = key.unwrap_or_default();
    let room = bytes.len().saturating_add(9).saturating_add(data.len());
    if room > u32::MAX as usize {
        return paged(bytes, key, force, 1 << 20);
    }
    let core = bytes.len() as u32;
    let mut digest = [0; 32];
    bytes.resize(room, 0);
    let n = vfy::vfy_canonical(&mut bytes, core, key.is_some(), data, force, &mut digest).unwrap();
    assert!(n > u64::from(core) && n <= bytes.len() as u64);
    bytes.truncate(n as usize);
    (bytes, digest)
}

// The same implementation runs under small test windows. Keep the
// original Vec and lend whole SHA blocks except on the last call.
pub(crate) fn paged(
    mut bytes: Vec<u8>,
    key: Option<&[u8]>,
    force: bool,
    page: usize,
) -> (Vec<u8>, [u8; 32]) {
    let mut header = [0xa5; 9];
    let data = key.unwrap_or_default();
    let n = vfy::vfy_tag(key.is_some(), data.len() as u64, &mut header).unwrap();
    bytes.extend_from_slice(&header[..n as usize]);
    for part in data.chunks(page) {
        let start = bytes.len();
        bytes.resize(start + part.len(), 0);
        assert!(vfy::vfy_transfer(part, &mut bytes[start..]).unwrap());
    }
    let mut words = [0; 8];
    let mut digest = [0xa5; 32];
    for (i, part) in bytes.chunks(page).enumerate() {
        match vfy::vfy_hash_page(
            &mut words,
            part,
            (i * page) as u64,
            bytes.len() as u64,
            force,
            &mut digest,
        )
        .unwrap()
        {
            1 => continue,
            2 => return (bytes, digest),
            _ => panic!("invalid canonical page"),
        }
    }
    unreachable!()
}
