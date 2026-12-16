use exact_engine_api::{Cause, Event, Turn, Verdict};

pub fn clock_time(turns: &[Turn]) -> f64 {
    let mut cause = Vec::with_capacity(turns.len());
    let mut accepted = Vec::with_capacity(turns.len());
    let mut times = Vec::with_capacity(turns.len());
    for turn in turns {
        let (kind, time) = match &turn.cause {
            Cause::ClockFired(f) => (1, f.now_ms),
            Cause::Event(Event::Clock { by_ms: None }) => (2, 0.),
            Cause::Event(Event::Clock { by_ms: Some(by) }) => (3, *by),
            _ => (0, 0.),
        };
        cause.push(kind);
        times.push(time.to_bits());
        accepted.push(u8::from(turn.verdict == Verdict::Accepted));
    }
    let mut result = [0];
    assert_eq!(
        crate::k::ses_cli_clock_time(&cause, &accepted, &times, &mut result).unwrap(),
        true
    );
    f64::from_bits(result[0])
}
