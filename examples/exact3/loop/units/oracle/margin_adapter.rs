fn lo_every(u: &super::Unit, count: usize, seen: usize) -> Option<String> {
    use super::lo_port::ffi;
    #[cfg(test)]
    if std::env::var("LOOP_UNIT_BYPASS").as_deref() == Ok("every") {
        return None;
    }
    let call = |buf: &mut [u8]| {
        ffi::lo_units_every(
            count as u64,
            seen as u64,
            u.measured_ms.is_some(),
            u.measured_ms.unwrap_or_default(),
            u.id.as_bytes(),
            u.check.as_bytes(),
            buf,
        )
        .unwrap()
    };
    let n = call(&mut []);
    if n == 0 {
        return None;
    }
    let mut dst = vec![0; n as usize];
    assert_eq!(call(&mut dst), n);
    Some(String::from_utf8(dst).unwrap())
}

impl Units {
    fn lo_margin(
        &self,
        copied: bool,
        path: &str,
        sum: u64,
        selected: &mut dyn Iterator<Item = usize>,
    ) -> Option<String> {
        use super::lo_port::ffi;
        #[cfg(test)]
        if std::env::var("LOOP_UNIT_BYPASS").as_deref() == Ok("margin") {
            return None;
        }
        let call = |keys: &[u64], text: &[u8], buf: &mut [u8]| {
            ffi::lo_units_margin(
                copied,
                sum,
                self.selection_margin_ms,
                path.as_bytes(),
                keys,
                text,
                buf,
            )
            .unwrap()
        };
        if call(&[], &[], &mut []) == 0 {
            return None;
        }
        let (keys, text) = super::lo_spans(selected.map(|i| &self.units[i].check));
        count_selection!(self.work.steps(keys.len() as u64));
        let n = call(&keys, &text, &mut []);
        let mut dst = vec![0; n as usize];
        assert_eq!(call(&keys, &text, &mut dst), n);
        Some(String::from_utf8(dst).unwrap())
    }
}

#[cfg(test)]
pub(super) fn lo_margin_contract() {
    let mut units = lo_empty();
    let u = super::Unit {
        id: "row".into(),
        check: "true".into(),
        measured_ms: Some(3001),
        ..Default::default()
    };
    assert!(lo_every(&u, 1, 1)
        .unwrap()
        .contains("3001 ms, over 3000 ms"));
    assert!(lo_every(&u, 0, 0).is_none());
    units.units.push(u);
    units.selection_margin_ms = 3000;
    let message = units
        .lo_margin(false, "a", 3001, &mut [0].into_iter())
        .unwrap();
    assert!(message.contains("units: [\"true\"]"));
}
