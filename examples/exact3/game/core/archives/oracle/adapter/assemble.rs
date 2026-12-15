use super::{gc, AutosaveError, Writer};
use std::collections::BTreeMap;
#[allow(dead_code)]
struct SpanRef {
    first_entity: u32,
    count: u32,
    blob_attempt: u64,
    offset: u32,
    len: u32,
    span_hash: u64,
}
fn assemble_column_spans(
    spans: &[SpanRef],
    blobs: &BTreeMap<u64, Vec<u8>>,
) -> Result<Vec<u8>, AutosaveError> {
    let mut tape = Writer::new();
    for s in spans {
        let b = &blobs[&s.blob_attempt];
        let mut raw = vec![0; b.len()];
        let r = gc::gc_archives_read_span(b, s.offset, s.len, s.span_hash, &mut raw).unwrap();
        assert_eq!(r.status, 0);
        tape.bytes(&raw[..r.length as usize]);
    }
    let mut dst = vec![0; tape.as_bytes().len() + 4];
    let r = gc::gc_archives_merge(
        tape.as_bytes(),
        0,
        u32::try_from(spans.len()).unwrap(),
        &mut dst,
        0,
    )
    .unwrap();
    if r.error != 0 {
        return Err(AutosaveError::Corrupt("column span run overflows u32"));
    }
    dst.truncate(r.end as usize);
    Ok(dst)
}
