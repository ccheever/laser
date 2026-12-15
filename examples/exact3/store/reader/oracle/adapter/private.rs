fn k_ranges(
    files: &[(u32, u64, u64)],
    runs: &[Vec<Named>],
    pages: &[(u32, u64, u64)],
    listed: &[(u32, u64, u64)],
    values: bool,
    skip: bool,
) -> bool {
    let mut directory = Vec::new();
    for &(id, end, used) in files {
        directory.extend([id as u64, end, used]);
    }
    let mut ranges = Vec::new();
    let mut keys = Vec::new();
    let mut lens = Vec::new();
    for (i, run) in runs.iter().enumerate() {
        for part in run {
            keys.extend_from_slice(&part.first);
            keys.extend_from_slice(&part.last);
            lens.extend([u32::try_from(i).unwrap(), u32::try_from(part.first.len()).unwrap(), u32::try_from(part.last.len()).unwrap()]);
            ranges.extend([part.file as u64, part.offset, part.length as u64, 0]);
        }
    }
    for &(id, p, n) in pages {
        ranges.extend([id as u64, p, n, u64::from(!values)]);
    }
    for &(id, p, n) in listed {
        ranges.extend([id as u64, p, n, 2]);
    }
    kchecks::sr_check_ranges(&directory, &ranges, &keys, &lens, values, skip).unwrap()
}
fn k_chain(
    b: &[u8],
    ids: &[u8; 24],
    from: usize,
    until: Option<usize>,
    chain: Chain,
) -> Result<(Vec<Segment>, usize), Outcome> {
    let mut info = alloc::vec![0;5+3*(b.len()/UNIT)];
    let mut bytes = alloc::vec![0;2*b.len()+UNIT];
    let status = kchecks::sr_test_chain(
        b,
        ids,
        from.try_into().unwrap(),
        until.map_or(u32::MAX, |x| x.try_into().unwrap()),
        chain != Chain::Sound,
        &mut info,
        &mut bytes,
    )
    .unwrap();
    if status != 0 {
        return Err(crate::adapter::decode(status, &[]));
    }
    let mut p = 0;
    let segments = (0..info[1] as usize)
        .map(|i| {
            let end = p + info[4 + i * 3] as usize;
            let view = bytes[p..end].to_vec();
            p = end;
            Segment {
                log: info[2 + i * 3],
                frame: info[3 + i * 3] as usize,
                view,
            }
        })
        .collect();
    Ok((segments, info[0] as usize))
}
