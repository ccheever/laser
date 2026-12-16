{
    let missing = admission.missing.len().try_into().unwrap();
    if adm::cp_require_supported(1, missing).unwrap() != 0 {
        return Ok(());
    }
    let mut reason = admission.require_supported().unwrap_err();
    let mut pool = Vec::new();
    let mut spans = Vec::with_capacity(admission.missing.len());
    for key in admission.missing.keys() {
        let at = u32::try_from(pool.len()).unwrap();
        let size = u32::try_from(key.len()).unwrap();
        spans.push(u64::from(at) | (u64::from(size) << 32));
        pool.extend_from_slice(key.as_bytes());
    }
    let mut bytes = vec![0; 128];
    loop {
        let n = adm::cp_admission_repair(SELECT, &pool, &spans, &mut bytes).unwrap();
        if n != u32::MAX {
            reason.push_str(core::str::from_utf8(&bytes[..n as usize]).unwrap());
            return Err(reason);
        }
        // Every span was made from this pool. Retry with a fresh output.
        bytes = vec![0; bytes.len().checked_mul(2).unwrap()];
    }
}
