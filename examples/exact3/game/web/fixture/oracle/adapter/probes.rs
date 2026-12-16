// Linked only by the native refusal probe. Select a single control in a
// fresh process. The control returns the Rust decision after entering K.
mod decisions {
    include!(env!("DISPATCH_ABI"));
}

fn control(site: &str) -> Option<bool> {
    if std::env::var("PROBE_FAULT").as_deref() == Ok(site) {
        Some(std::env::var_os("PROBE_RESTORE").is_some())
    } else {
        None
    }
}

fn setup_fault(mode: u64) -> u32 {
    let value = decisions::ffi::gwf_setup_fault(mode).unwrap();
    match control("setup") {
        None => value,
        Some(false) => 0,
        Some(true) => match mode {104 => 1, 105 => 2, _ => 0},
    }
}

fn probe_look(mode: u64) -> u32 {
    let value = decisions::ffi::gwf_look(mode).unwrap();
    match control("look") {
        None => value,
        Some(false) => 0,
        Some(true) => match mode {100 => 1, 101 => 2, 103 => 3, _ => 0},
    }
}

fn probe_tick(mode: u64) {
    let mut buf = [0; 1108];
    let n = decisions::ffi::gwf_probe_tick(mode, &mut buf).unwrap();
    match control("tick") {
        None if n != 0 => panic!("{}", std::str::from_utf8(&buf[..n as usize]).unwrap()),
        Some(true) if mode == 102 => panic!("{}tail-fix", "λ".repeat(550)),
        _ => {}
    }
}
