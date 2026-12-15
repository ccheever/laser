fn encoded(k: EntityKey) -> u64 {
    (u64::from(k.index) << 32) | u64::from(k.generation)
}
fn pair_keys(p: Pair) -> [u64; 2] {
    [encoded(p.low), encoded(p.high)]
}
fn pair_row<T>(rows: &[T], p: Pair, get: impl Fn(&T) -> Pair) -> usize {
    let n = u32::try_from(rows.len()).unwrap();
    let mut pos = [0, n, n / 2, n];
    while pos[0] < pos[1] {
        let [a, b] = pair_keys(get(&rows[pos[2] as usize]));
        if !ps::ps_seek(encoded(p.low), encoded(p.high), a, b, &mut pos).unwrap() {
            break;
        }
    }
    pos[3] as usize
}
fn order_rows<T>(rows: &mut Vec<T>, get: impl Fn(&T) -> [u64; 2]) -> Vec<u64> {
    let mut keys: Vec<_> = rows.iter().flat_map(get).collect();
    let mut order = vec![0; rows.len()];
    ps::ps_pair_swaps(&mut keys, &mut order).unwrap();
    let mut payload: Vec<_> = rows.drain(..).map(Some).collect();
    rows.extend(
        order
            .into_iter()
            .map(|j| payload[j as usize].take().unwrap()),
    );
    keys
}
