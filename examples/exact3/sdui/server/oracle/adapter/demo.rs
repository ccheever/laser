pub fn demo_screen_slot_updates(
    section: &str,
    revision: u32,
    server_clicks: u32,
) -> (String, String) {
    let mut data = vec![0; 256];
    let r = ss_bindings::ffi::ss_demo_screen_slot_updates(
        section.as_bytes(),
        revision,
        server_clicks,
        &mut data,
    )
    .unwrap();
    assert_ne!(r, 0);
    data.truncate((r >> 32) as usize);
    let second = data.split_off(r as u32 as usize);
    (
        String::from_utf8(data).unwrap(),
        String::from_utf8(second).unwrap(),
    )
}

pub fn build_pendulum_artifact_html() -> String {
    let mut data = vec![0; 8192];
    let n = ss_bindings::ffi::ss_build_pendulum_artifact_html(&mut data).unwrap();
    assert_ne!(n, 0);
    data.truncate(n as usize);
    String::from_utf8(data).unwrap()
}
