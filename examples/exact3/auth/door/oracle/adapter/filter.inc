// The queue owns non-Copy host capabilities. Lend their generation
// words, then execute exactly the stable moves selected by K.
pub(crate) fn select_current<T>(mut values: Vec<T>, generation: u64, issued: impl Fn(&T) -> u64) -> Vec<T> {
    let mut state = ad_bindings::AdDrain::default();
    let mut rows = [ad_bindings::AdMove::default(); 64];
    while (state.read as usize) < values.len() {
        let tail = &values[state.read as usize..];
        let n = rows.len().min(tail.len());
        for (row, item) in rows[..n].iter_mut().zip(tail) {
            row.generation = issued(item);
        }
        let k = ad_bindings::ad_filter(&mut state, &mut rows[..n], generation).unwrap();
        for mv in &rows[..k as usize] {
            values.swap(mv.source as usize, mv.target as usize);
        }
    }
    values.truncate(state.written as usize);
    values
}
