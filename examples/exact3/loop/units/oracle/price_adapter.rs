impl Active<'_> {
    fn apply(&mut self, position: usize, (index, entering): Event) {
        count_selection!(self.units.work.steps(1));
        #[cfg(any(test, debug_assertions))]
        if std::env::var("LOOP_UNIT_BYPASS").as_deref() == Ok("price_event") {
            return;
        }
        let status = super::lo_port::ffi::lo_units_price_event(
            &self.words,
            position.try_into().unwrap(),
            index.try_into().unwrap(),
            entering,
            cfg!(debug_assertions),
            &mut self.state,
        )
        .unwrap();
        assert_eq!(status, 0, "budget event failed");
        self.sum = self.state[0];
        let at = 1 + index * 6;
        let depth = self.state[at + 1] as usize;
        self.coverage[index] = self.state[at + 2] as usize;
        if depth == 0 {
            self.rows.remove(&index);
        } else {
            self.rows.insert(index, (self.state[at] as usize, depth));
        }
    }
}

fn lo_begin(units: &Units) -> (Vec<u64>, Vec<u64>) {
    let (words, text) = lo_rows(units);
    let mut state = vec![0; 1 + 8 * units.units.len()];
    #[cfg(test)]
    if std::env::var("LOOP_UNIT_BYPASS").as_deref() == Ok("price_start") {
        return (words, state);
    }
    let need =
        super::lo_port::ffi::lo_units_price_start(&words, text.as_bytes(), &mut state).unwrap();
    assert_eq!(need, state.len() as u64);
    (words, state)
}

#[cfg(test)]
pub(super) fn lo_budget_contract() {
    let mut units = lo_empty();
    for measured in [7, 11] {
        units.units.push(super::Unit {
            check: "a".into(),
            measured_ms: Some(measured),
            ..Default::default()
        });
    }
    let mut a = Active::new(&units);
    a.apply(0, (0, true));
    assert_eq!(a.sum, 7);
    a.apply(0, (1, true));
    assert_eq!(a.sum, 11);
    a.apply(1, (1, false));
    assert_eq!((a.sum, a.coverage[1]), (7, 1));
}
