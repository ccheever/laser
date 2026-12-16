fn turn_page(turns: &[exact_engine_api::Turn], rows: &mut [k::SesCliTurn]) {
    for (row, t) in rows.iter_mut().zip(turns) {
        let (kind, ms, ticket) = match &t.cause {
            Cause::ClockFired(f) => (2, f.now_ms, 0),
            Cause::Event(Event::Clock { by_ms: Some(n) }) => (1, *n, 0),
            Cause::Deliver(ticket) => (3, 0., *ticket),
            _ => (0, 0., 0),
        };
        *row = k::SesCliTurn { kind, verdict: t.verdict as u32, ms, ticket };
    }
}

pub fn clock_time(turns: &[exact_engine_api::Turn]) -> f64 {
    let mut now = 0.;
    let mut rows = [k::SesCliTurn::default(); 64];
    for page in turns.chunks(rows.len()) {
        turn_page(page, &mut rows);
        now = k::ses_cli_fold(now, &rows[..page.len()]).unwrap();
    }
    now
}
