// Host storage for path handles. K selects both comparisons and transfers.
pub(crate) fn ordered(paths: Vec<std::path::PathBuf>) -> Vec<std::path::PathBuf> {
    let count = paths.len() as u64;
    let mut slots: Vec<_> = paths.into_iter().map(Some).collect();
    let mut next = Vec::with_capacity(slots.len());
    let mut state = [0u64; 5];
    loop {
        let raw = |i: u64| slots.get(i as usize).and_then(Option::as_ref)
            .map(|path| path.as_os_str().as_encoded_bytes()).unwrap_or_default();
        let reply = k::mac_launch_order(count, raw(state[2]), raw(state[3]), &mut state).unwrap();
        assert!((1..=4).contains(&reply), "invalid path merge reply {reply}");
        match reply {
            1 => {}
            2 => next.push(Some(slots[state[4] as usize].take().unwrap())),
            3 => {
                assert_eq!(next.len(), slots.len());
                std::mem::swap(&mut slots, &mut next);
                next.clear();
            }
            4 => return slots.into_iter().map(Option::unwrap).collect(),
            _ => unreachable!(),
        }
    }
}
