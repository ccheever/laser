pub(crate) fn larger(capacity: usize) -> Option<usize> {
    let next = capacity.saturating_mul(2).clamp(1, u32::MAX as usize);
    (next > capacity).then_some(next)
}

fn emit(mode: u32, flags: u32, src: &str, inputs: &[u32]) -> Result<String, String> {
    let mut dst = vec![0; src.len().max(64).min(u32::MAX as usize)];
    loop {
        let mut issue = [u32::MAX];
        let mut n = web_leaf_updates_emit(mode, flags, src.as_bytes(), inputs, &mut issue, &mut dst)
            .map_err(|e| format!("leaf emission: {e:?}"))?;
        let failed = n == -3;
        if failed {
            n = web_derives_hook_error(issue[0], &mut dst)
                .map_err(|e| format!("leaf diagnostic: {e:?}"))?;
        }
        if n == -1 {
            let next = larger(dst.len()).ok_or("leaf output exceeds the K slice range")?;
            dst.resize(next, 0);
            continue;
        }
        dst.truncate(usize::try_from(n).map_err(|_| format!("invalid leaf result {n}"))?);
        let text = String::from_utf8(dst).map_err(|e| e.to_string())?;
        return if failed { Err(text) } else { Ok(text) };
    }
}
