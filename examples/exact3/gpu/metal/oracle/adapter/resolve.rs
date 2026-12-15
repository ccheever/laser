#[allow(unsafe_code, unused_imports, dead_code)]
mod k {
    include!(concat!(env!("GM_WORK"), "/abi/counter.rs"));
}

pub(crate) fn resolve_timestamps(
    buffer: &ProtocolObject<dyn MTLCounterSampleBuffer>,
    sample_count: usize,
) -> Option<Vec<u64>> {
    if !k::gm_counter_query(sample_count as u64).unwrap() {
        return None;
    }
    if !k::gm_counter_range(sample_count as u64, buffer.sampleCount() as u64).unwrap() {
        return None;
    }
    let range = objc2_foundation::NSRange::new(0, sample_count);
    // SAFETY: K authorized this range after GPU completion.
    let data = unsafe { buffer.resolveCounterRange(range) }?;
    let bytes = data.to_vec();
    let words = k::gm_counter_words(sample_count as u32, bytes.len() as u64).unwrap();
    if words == 0 {
        return None;
    }
    let mut samples = vec![0; words as usize];
    k::gm_counter_decode(&bytes, &mut samples)
        .unwrap()
        .then_some(samples)
}
