thread_local! { static LO_CARGO:std::cell::Cell<Option<usize>>=const{std::cell::Cell::new(None)}; }

fn lo_scope_log(step: &Step, answer: u64) {
    use std::io::Write;
    let Some(path) = std::env::var_os("LOOP_SCOPE_OBSERVATIONS") else {
        return;
    };
    let msg = serde_json::to_string(&(&step.assignments, &step.words, answer)).unwrap();
    let mut f = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(path)
        .unwrap();
    writeln!(f, "{msg}").unwrap();
}

#[test]
fn lo_scope_cases() {
    for step in lo_scope_inputs() {
        lo_scope_log(&step, lo_reference(&step));
    }
}
