// The logical message is not bounded by the ABI. Keep the input windows
// small, even on a 64-bit host. K retains the partial block across cuts.
const WINDOW: usize = 64 * 1024;

pub(super) fn stream_hash(parts: &[&[u8]]) -> [u8; 32] {
    let mut state = [0; 8];
    let mut tail = [0; 64];
    let mut digest = [0; 32];
    let mut size = 0;
    for part in parts {
        for chunk in part.chunks(WINDOW) {
            size = gm_digest::gm_stream_update(&mut state, &mut tail, size, chunk).unwrap();
        }
    }
    let count = gm_digest::gm_stream_finish(&state, &tail, size, &mut digest).unwrap();
    assert_eq!(count as usize, digest.len());
    digest
}

pub(super) fn wide_key(build: &[u8], gpu: &str, families: u16, seals: &[u8]) -> [u8; 32] {
    let mut header = [0; 74];
    let n = gm_digest::gm_stream_header(
        &stream_hash(&[build]),
        &stream_hash(&[gpu.as_bytes()]),
        families.into(),
        &mut header,
    )
    .unwrap() as usize;
    stream_hash(&[&header[..n], seals])
}

pub(super) fn wide_envelope(key: [u8; 32], data: Vec<u8>) -> Vec<u8> {
    let mut header = [0; 40];
    let n = gm_digest::gm_stream_header(&key, &[], 0, &mut header).unwrap() as usize;
    let prefix = &header[..n];
    let seal = stream_hash(&[prefix, &data]);
    [prefix, &data, &seal].concat()
}

pub(super) fn wide_payload(bytes: &[u8], key: [u8; 32]) -> Option<&[u8]> {
    let end = gm_digest::gm_stream_end(bytes.len() as u64).unwrap() as usize;
    if end == 0 {
        return None;
    }
    let (record, seal) = bytes.split_at(end);
    let digest = stream_hash(&[record]);
    gm_digest::gm_stream_accept(&record[..40], &key, seal, &digest)
        .unwrap()
        .then(|| &record[40..])
}
