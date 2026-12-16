fn feedback_gate(mode: &ConsentMode) -> u32 {
    match mode {
        ConsentMode::Ask => 0,
        ConsentMode::Local => 1,
        ConsentMode::Always => 2,
        ConsentMode::Never => 3,
    }
}
fn policy_message(id: u32) -> String {
    let mut buf = [0; 128];
    let n = k::xcli_policy_message(id, &mut buf).unwrap();
    std::str::from_utf8(&buf[..n as usize]).unwrap().to_owned()
}
fn policy(
    mode: &ConsentMode,
    auto: &str,
    available: bool,
    tty: bool,
    sandbox: bool,
    allow: bool,
    tier: u64,
    matches: usize,
    hits: usize,
) -> (bool, Option<String>) {
    let id = k::xcli_feedback_policy(
        feedback_gate(mode),
        auto.as_bytes(),
        available,
        tty,
        sandbox,
        allow,
        tier,
        matches as u64,
        hits as u64,
    )
    .unwrap();
    match id {
        1 => (false, None),
        9 => (true, None),
        2..=8 => (false, Some(policy_message(id))),
        _ => panic!("invalid feedback policy response"),
    }
}
