type Live = std::collections::BTreeSet<u32>;
fn node_index(live: &Live, events: &[u32]) -> (Vec<u32>, Vec<u32>) {
    let mut ids = live.clone();
    ids.extend(events);
    (ids.into_iter().collect(), live.iter().copied().collect())
}
