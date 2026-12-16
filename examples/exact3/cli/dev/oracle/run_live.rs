pub fn run(fault: u32, port: Option<u16>, plan: &[usize]) -> Vec<String> {
    with(|s| {
        *s = Script {
            fault,
            plan: plan.to_vec(),
            ..Script::default()
        }
    });
    match DevServer::bind("β".into(), port) {
        Err(e) => record(format!("err {e}")),
        Ok(mut d) => {
            record(d.url());
            for _ in plan {
                let r = d.rebuild();
                let state = d.state.read().unwrap();
                record(format!(
                    "{:?} {} {} {} {:?} {:?} {:?} {:?} {:?} {}",
                    r.source_paths,
                    r.passed,
                    r.revision,
                    r.summary,
                    r.warnings,
                    state.revision,
                    state.dir,
                    state.routes,
                    state.error_html,
                    d.rebuilds()
                ));
            }
            if fault % 2 == 0 {
                d.shutdown();
                d.shutdown()
            }
        }
    }
    with(|s| std::mem::take(&mut s.trace))
}
fn handle_connection(_: Stream, port: u16, _: &RwLock<ActiveState>) {
    record(format!("handle {port}"))
}
pub fn listen(fault: u32, poll: &[u8]) -> Vec<String> {
    with(|s| {
        *s = Script {
            fault,
            poll: poll.to_vec(),
            ..Script::default()
        }
    });
    let state = Arc::new(RwLock::new(ActiveState {
        revision: String::new(),
        dir: None,
        routes: Arc::default(),
        error_html: None,
    }));
    serve_loop(TcpListener(3123), 3123, state, Stop);
    HELD.with(|v| v.borrow_mut().clear());
    with(|s| std::mem::take(&mut s.trace))
}
