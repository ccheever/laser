// The private Rust module is copied verbatim before this observation code.
// This function alone changes the output convention to a borrowed slice.
pub fn gather_into(src: &[u32], dst: &mut [u32]) {
    let mut parts = Parts::default();
    for &id in src {
        parts.push(id);
    }
    let mut start = 0;
    for page in parts.full.into_iter().chain([parts.last]) {
        dst[start..start + page.len()].copy_from_slice(&page);
        start += page.len();
    }
    assert_eq!(start, src.len());
}

pub fn gather_allocated(src: &[u32]) -> Vec<u32> {
    let mut parts = Parts::default();
    for &id in src {
        parts.push(id);
    }
    finish(parts.gather(&mut Work::default()))
}

pub fn schedule(amounts: &[u32]) -> (u32, u8) {
    let mut w = Work::default();
    w.can_wait_for_shaping = true;
    let mut n = 0;
    for &amount in amounts {
        n += w.due_chunk(amount as usize) as u32;
    }
    (n, w.steps)
}
