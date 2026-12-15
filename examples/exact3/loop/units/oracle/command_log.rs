thread_local! {
    static LO_VISITS: std::cell::RefCell<Vec<(String,bool)>>=const {std::cell::RefCell::new(Vec::new())};
}

fn lo_visit(word: &str, ok: bool) -> bool {
    LO_VISITS.with(|v| v.borrow_mut().push((word.to_owned(), ok)));
    ok
}

fn lo_command_log(command: &str, queries: &[(String, bool)], answer: &Result<(), String>) {
    use std::io::Write;
    let Some(path) = std::env::var_os("LOOP_COMMAND_OBSERVATIONS") else {
        return;
    };
    let mut f = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(path)
        .unwrap();
    let msg = answer
        .as_ref()
        .err()
        .map(|s| s.as_bytes())
        .unwrap_or_default();
    let line = serde_json::to_string(&(command.as_bytes(), queries, msg)).unwrap();
    writeln!(f, "{line}").unwrap();
}

#[test]
fn lo_command_cases() {
    for s in lo_commands() {
        for limit in 0..=3 {
            let mut visits = Vec::new();
            let reply = lo_command_stock::run(&s, &mut |w| {
                let ok = visits.len() < limit;
                visits.push((w.to_owned(), ok));
                ok
            });
            lo_command_log(&s, &visits, &reply);
        }
    }
}
