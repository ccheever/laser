pub(super) fn sample(history: &mut History, busy: f64, full: f64) -> [f64; 2] {
    history.add(busy, full);
    let &(x, y) = history.readings.back().unwrap();
    [x, y]
}
