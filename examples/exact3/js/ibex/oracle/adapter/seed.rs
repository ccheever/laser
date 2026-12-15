fn ibx_agent(seed: u64, turn: bool) -> [u32; 33] {
    let mut state = [0; 33];
    assert!(crate::k::ibx_seed(seed, turn, &mut state).unwrap());
    state
}
fn ibx_prelude_cb(st: &Rc<RefCell<CallHostState>>, i: usize) -> CapCallback {
    match crate::k::ibx_prelude(u32::try_from(i).expect("fixed prelude index"), false).unwrap() {
        1..=4 => make_console_cb(st.clone(), ibx_prelude_name(i, false)),
        5 => make_get_random_values_cb(st.clone()),
        6 => make_random_uuid_cb(st.clone()),
        7 => make_subtle_digest_cb(),
        _ => unreachable!(),
    }
}

fn ibx_prelude_name(index: usize, probe: bool) -> String {
    let mut buf = [0; 16];
    let desc = crate::k::ibx_host_binding(u32::try_from(index).unwrap(), probe, &mut buf).unwrap();
    assert_ne!(desc, 0);
    std::str::from_utf8(&buf[..(desc >> 8) as usize])
        .unwrap()
        .to_owned()
}
