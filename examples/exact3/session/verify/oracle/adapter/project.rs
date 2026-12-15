pub fn projected(mut bytes: Vec<u8>, key: Option<&[u8]>, force: bool) -> (Vec<u8>, [u8; 32]) {
    let mut digest = [0; 32];
    let core = u32::try_from(bytes.len()).unwrap();
    let data = key.unwrap_or_default();
    bytes.resize(bytes.len() + 9 + data.len(), 0);
    let n = vfy::vfy_canonical(&mut bytes, core, key.is_some(), data, force, &mut digest).unwrap();
    assert!(n > u64::from(core) && n <= bytes.len() as u64);
    bytes.truncate(n as usize);
    (bytes, digest)
}
