fn key_for(
    build: &[u8],
    gpu: &str,
    families: u16,
    artifacts: impl Iterator<Item = [u8; 32]>,
) -> [u8; 32] {
    let rows = artifacts.collect::<Vec<_>>();
    let mut key = [0; 32];
    let mut encode = |scratch: &mut [u8]| {
        gm_archive::gm_archive_key(
            build,
            gpu.as_bytes(),
            families.into(),
            rows.as_flattened(),
            scratch,
            &mut key,
        )
        .unwrap()
    };
    let n = encode(&mut []);
    encode(&mut vec![0; n as usize]);
    key
}

fn envelope(key: [u8; 32], data: Vec<u8>) -> Vec<u8> {
    let n = gm_archive::gm_archive_seal(&key, &data, &mut []).unwrap();
    let mut bytes = vec![0; n as usize];
    gm_archive::gm_archive_seal(&key, &data, &mut bytes).unwrap();
    bytes
}

fn payload(bytes: &[u8], key: [u8; 32]) -> Option<&[u8]> {
    let end = gm_archive::gm_archive_payload(bytes, &key).unwrap() as usize;
    (end != 0).then(|| &bytes[40..end])
}
