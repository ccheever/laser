fn delta(before: &[MountKey], now: &[MountKey]) -> Mounts {
    use resident_k::{SesResidentMountKey, SesSpan};
    let mut data = Vec::new();
    let mut words = Vec::new();
    let mut rows = Vec::with_capacity(before.len()+now.len());
    for m in before.iter().chain(now) {
        let first = words.len().try_into().unwrap();
        for s in &m.keys {
            words.push(SesSpan { first: data.len().try_into().unwrap(), count: s.len().try_into().unwrap() });
            data.extend_from_slice(s.as_bytes());
        }
        let keys = SesSpan { first, count: m.keys.len().try_into().unwrap() };
        rows.push(SesResidentMountKey { address: m.address, keys });
    }
    let mut a = vec![0; now.len()];
    let mut b = vec![0; before.len()];
    let d = resident_k::ses_resident_mount_delta(&rows, before.len().try_into().unwrap(),
        &words, &data, &mut a, &mut b).unwrap();
    assert_eq!(d.ended, 1);
    let select = |rows: &[MountKey], ids: &[u32]| ids.iter().map(|&i| rows[i as usize].clone()).collect();
    (select(now, &a[..d.added as usize]), select(before, &b[..d.removed as usize]), true)
}
