fn read_loan(state: &BakeEval, i: usize, op: u8) -> Vec<u8> {
    let failed = state.failed_resources.get(i).and_then(Option::as_ref);
    let mut b = vec![
        op,
        state.resources.get(i).is_some_and(Option::is_some) as u8,
        state.pending_resources.get(i).copied().unwrap_or_default() as u8,
        state.current_resources.get(i).copied().unwrap_or_default() as u8,
        failed.is_some() as u8,
    ];
    if let Some((code, msg, why)) = failed {
        for text in [code, msg, why] {
            b.extend(u32::try_from(text.len()).unwrap().to_le_bytes());
            b.extend(text.as_bytes());
        }
    }
    b
}
