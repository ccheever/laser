pub fn clock_time(turns: &[exact_engine_api::Turn]) -> f64 {
    let mut now = 0.;
    for t in turns {
        let (kind, ms) = match &t.cause {
            Cause::ClockFired(f) => (2, f.now_ms),
            Cause::Event(Event::Clock { by_ms: Some(n) }) => (1, *n),
            _ => (0, 0.),
        };
        now = k::ses_cli_clock_time(now, kind, t.verdict as u32, ms).unwrap();
    }
    now
}
