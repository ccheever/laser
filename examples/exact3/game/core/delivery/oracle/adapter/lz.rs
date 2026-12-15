use crate::{data::DecodeError, gc};

#[allow(dead_code)]
pub(crate) const MIN_BYTES: usize = 512;

fn loan(src: &[u8], decode: bool) -> (gc::GcBlockResult, Vec<u8>) {
    let capacity = gc::gc_delivery_loan(src, decode, false).unwrap();
    let mut dst = vec![0; capacity as usize];
    let mut r = gc::gc_section_append(src, &mut dst, 0, decode).unwrap();
    if decode && r.status == 3 {
        // A short loan validates the block, including the final length.
        let need = gc::gc_delivery_loan(src, true, true).unwrap();
        dst.resize(need as usize, 0);
        r = gc::gc_section_append(src, &mut dst, 0, true).unwrap();
    }
    dst.truncate(r.length as usize);
    (r, dst)
}

pub(crate) fn compress(src: &[u8]) -> Option<Vec<u8>> {
    if !gc::gc_lz_candidate(src.len() as u64).unwrap() {
        return None;
    }
    match loan(src, false) {
        (r, dst) if r.status == 0 => Some(dst),
        (r, _) if r.status == 1 => None,
        (r, _) => panic!("unexpected K compression status {}", r.status),
    }
}

pub(crate) fn decompress(src: &[u8]) -> Result<Vec<u8>, DecodeError> {
    match loan(src, true) {
        (r, dst) if r.status == 0 => Ok(dst),
        (r, _) if r.status == 2 => Err(DecodeError::Invalid {
            at: r.at as usize,
            what: "valid compact save section",
        }),
        (r, _) => panic!("unexpected K decode status {}", r.status),
    }
}
