fn first_refusal(turns: &[exact_engine_api::Turn], wanted: Option<Ticket>) -> Option<&exact_engine_api::Turn> {
    let mut rows = [k::SesCliTurn::default(); 64];
    for page in turns.chunks(rows.len()) {
        turn_page(page, &mut rows);
        let index = k::ses_cli_refusal(&rows[..page.len()], wanted.is_some(), wanted.unwrap_or_default()).unwrap();
        if index != 0 { return Some(&page[index as usize - 1]) }
    }
    None
}

fn work_ids(work: &[Work<CapabilityInfo>]) -> Vec<u64> {
    work.iter().map(|w| w.capability.ticket).collect()
}

fn capability(work: Vec<Work<CapabilityInfo>>, wanted: Option<Ticket>) -> Option<CapabilityInfo> {
    let mut offset = 0;
    for page in work.chunks(u32::MAX as usize) {
        let index = k::ses_cli_capability(&work_ids(page), wanted.is_some(), wanted.unwrap_or_default()).unwrap();
        if index != 0 {
            return work.into_iter().nth(offset + index as usize - 1).map(|w| w.capability)
        }
        offset += page.len();
    }
    None
}

fn release_rows(host: bool, work: &[Work<CapabilityInfo>], keys: &[u64]) -> Vec<Value> {
    let mut values = Vec::new();
    for page in work.chunks(u32::MAX as usize) {
        let mut selected = vec![0; page.len()];
        let ids = work_ids(page);
        let mut remaining = keys;
        while remaining.len() > u32::MAX as usize {
            let (batch, rest) = remaining.split_at(u32::MAX as usize);
            k::ses_cli_filter(host, false, batch, &ids, &mut selected).unwrap();
            remaining = rest;
        }
        let count = k::ses_cli_filter(host, true, remaining, &ids, &mut selected).unwrap();
        values.extend(selected[..count as usize].iter().map(|&i| released(&page[i as usize])));
    }
    values
}
