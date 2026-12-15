use crate::{render::Wire, AdvanceOutcome, AudioSummary, StopReason};
mod original {
    use super::*;
    use crate::{
        actionability::group_owner_actionability, Observation, OwnerActionability, StopReason,
        MAX_LOOK_OWNERS_REPORTED,
    };
    use std::fmt::Write as _;
    include!(concat!(env!("WORK"), "/render.rs"));
    pub fn advance(o: &AdvanceOutcome) -> String {
        let mut s = new_session();
        encode_advance_with_observe(&mut s, o, None)
    }
}
fn compare(wire: Wire, s: String, kind: u8) {
    let mut row = vec![kind];
    crate::clock::field(&mut row, &wire.0);
    row.extend(s.as_bytes());
    crate::emit("render", &row);
}
pub fn run() {
    let mut s = new_session();
    s.press_leased(Player(0), "right", Some("g1")).unwrap();
    s.pointer_leased(
        Player(0),
        ViewId(2),
        PointerPhase::Down,
        1.,
        2.,
        [16, 16],
        1.,
        Some("g1"),
    )
    .unwrap();
    s.save_checkpoint("a").unwrap();
    for i in 0..3 {
        if i != 0 {
            s.step(i).unwrap();
        }
        let mut o = s.observe(ObserveMask(127), &LookFilter::default(), ViewId(0));
        if i == 1 {
            o.looks = Some(include!(concat!(env!("WORK"), "/snapshot.rs")));
            o.audio = Some(AudioSummary {
                peak_dbfs: -2.5625,
                rms_dbfs: -0.0,
                clipped_samples: 2,
                silent: false,
                dropped_voices: 1,
                late_commands: 0,
            });
            o.screenshot_png = Some(vec![0, 15, 16, 128, 255]);
            let delta = o.facts_delta.as_mut().unwrap();
            delta.removed.push("old".into());
            delta.added.push(("a".into(), FactValue::Text("quote\"".into())));
        }
        let mut wire = Wire::default();
        wire.observation(&o);
        compare(wire, original::encode_observation(&o), 0);
    }
    for reason in [
        StopReason::Paused,
        StopReason::CompletedSteps,
        StopReason::PausedBecame(true),
        StopReason::Event {
            name: "🚀".into(),
            tick: Tick(10),
        },
        StopReason::BudgetReached { max_ticks: 12 },
        StopReason::FactChanged {
            key: "q".into(),
            before: None,
            after: Some(FactValue::Bool(false)),
        },
        StopReason::FactThreshold {
            key: "x".into(),
            value: FactValue::Milli(-2),
        },
    ] {
        let o = AdvanceOutcome {
            start_tick: Tick(3),
            end_tick: Tick(10),
            ticks_run: 7,
            world_hash: 0x1234,
            stopped_by: reason,
        };
        let mut wire = Wire::default();
        wire.advance(&o, None);
        compare(wire, original::advance(&o), 1);
    }
    for f in [
        0.,
        -0.,
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        0.0625,
        0.1875,
        1.2355,
        -0.0007,
        0.0004,
        f32::MAX,
        f32::MIN_POSITIVE,
        4095.9998,
    ] {
        let mut row = f.to_le_bytes().to_vec();
        row.extend(format!("{f:.3}").as_bytes());
        crate::emit("fixed", &row);
    }
}
