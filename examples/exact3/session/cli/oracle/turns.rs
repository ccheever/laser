fn turns(events: &[(u8, bool, f64)]) -> Vec<Turn> {
    let mut epoch = exact_engine_api::reply_authority::ReplyEpoch::default();
    let mut turns = vec![];
    for &(code, accepted, time) in events {
        let cause = match code {
            0 => Cause::Open("/".to_string()),
            1 => Cause::ClockFired(Box::new(ClockFiring {
                arm: ArmedDeadline {
                    time: Deadline {
                        at_ms: 0.,
                        now_ms: 0.,
                        tolerance_ms: 1.,
                    },
                    construction: epoch.construction(1),
                    owner: 1,
                },
                now_ms: time,
                step: None,
                live: None,
                arrival: None,
            })),
            2 => Cause::Event(Event::Clock { by_ms: None }),
            3 => Cause::Event(Event::Clock { by_ms: Some(time) }),
            _ => unreachable!(),
        };
        let verdict = if accepted {
            Verdict::Accepted
        } else {
            Verdict::AppRefused
        };
        turns.push(Turn {
            index: turns.len() as u64,
            cause,
            reads: vec![],
            writes: vec![],
            verdict,
            released: vec![],
            cancelled: vec![],
            url: "/".into(),
            arrival: None,
        });
    }
    turns
}
