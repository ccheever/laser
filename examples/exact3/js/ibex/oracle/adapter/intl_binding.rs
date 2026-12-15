fn ibx_intl_entry(mode: &IntlMode<'_>, i: usize) -> (String, CapCallback) {
    let mut bytes = [0u8; 18];
    let desc = crate::k::ibx_intl_binding(
        u32::try_from(i).unwrap(),
        matches!(mode, IntlMode::Probe(_)),
        &mut bytes,
    )
    .unwrap();
    let cb = match (mode, desc & 255) {
        (IntlMode::Live(p), 1) => make_number_format_ctor((*p).clone()),
        (IntlMode::Live(p), 2) => make_datetime_format_ctor((*p).clone()),
        (IntlMode::Live(p), 3) => make_plural_rules_ctor((*p).clone()),
        (IntlMode::Live(p), 4) => make_list_format_ctor((*p).clone()),
        (IntlMode::Live(p), 5) => make_relative_time_format_ctor((*p).clone()),
        (IntlMode::Probe(calls), 255) => crate::host::probe_cap(calls.clone()),
        _ => unreachable!("K Intl callback"),
    };
    (
        std::str::from_utf8(&bytes[..(desc >> 8) as usize])
            .unwrap()
            .to_owned(),
        cb,
    )
}
