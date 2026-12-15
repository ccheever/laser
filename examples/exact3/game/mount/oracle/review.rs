// Child of the private ledger in both disposable Cargo workspaces.
use super::*;
use crate::{channel, Forecast, FrameExecutor, NoticeWake, TargetKind, Wait, WindowId};
use exact_game_host::{FrameClock, ViewFacts, WallTime};
use std::{cell::Cell, rc::Rc};

fn observe(name: &str, answer: String) {
    let row = format!("{name} {answer}");
    if let Some(dir) = std::env::var_os("GM_REVIEW") {
        std::fs::write(std::path::Path::new(&dir).join(name), &row).unwrap();
    }
    assert!(
        include_str!("review.txt").lines().any(|line| line == row),
        "{row}"
    );
}

#[test]
fn cap_rounds_up() {
    let mut result = vec![];
    for hz in [1, 2, 3, 60, 144, 1_000_000_000, 1_000_000_001, u32::MAX] {
        let now = Rc::new(Cell::new(0));
        let clock = now.clone();
        let mut f = Forecast::with_clock(
            1.try_into().unwrap(),
            WallTime(0),
            move || clock.get(),
            move |d| now.set(d.unwrap().as_nanos().try_into().unwrap()),
        );
        f.cap(hz.try_into().unwrap());
        f.updates(true).unwrap();
        let wake = NoticeWake::default();
        wake.bind();
        let Wait::Update { target, period, .. } = f.wait(&wake.arm(), None, u64::MAX).unwrap()
        else {
            panic!("missing update at {hz}")
        };
        result.push((hz, target, period));
    }
    observe("cap", format!("{result:?}"));
}

#[test]
fn duplicate_early_answer() {
    use Presentation::*;
    let mut answers = vec![];
    for first in [NotReported, PresentSkipped, Presented { at: 30 }] {
        for second in [NotReported, PresentSkipped, Presented { at: 32 }] {
            let mut l = Ledger::default();
            let id = SubmissionId(1);
            l.picture(
                id,
                FrameTiming {
                    kind: TargetKind::Display,
                    clock: FrameClock {
                        began: HostTime(1),
                        target: HostTime(2),
                        period: 1,
                    },
                },
                Some(0),
                SurfaceId(1),
            );
            for p in [first.clone(), second] {
                assert!(l.answer(id, p, |_| panic!("premature receipt")).is_none());
            }
            answers.push(buffered(&l));
        }
    }
    observe("early", format!("{answers:?}"));
}

#[test]
fn surface_run_boundaries() {
    let runs: Vec<_> = (1..=140)
        .map(|i| (SubmissionId(i * 2), SurfaceId(10 + (i % 3) as u32)))
        .collect();
    let ids = [
        0,
        1,
        2,
        3,
        4,
        5,
        6,
        127,
        128,
        129,
        130,
        131,
        139,
        140,
        141,
        142,
        255,
        256,
        257,
        258,
        279,
        280,
        281,
        u64::MAX,
    ];
    let mut answers = vec![];
    for n in [0, 1, 3, 64, 65, 140] {
        answers.extend(ids.map(|id| surface(&runs[..n], SubmissionId(id), SurfaceId(7)).0));
    }
    observe("surface", format!("{answers:?}"));
}

#[test]
fn last_window_slot() {
    let (mut h, _n) = channel::<(), u32>();
    let facts = ViewFacts {
        points: [1., 1.],
        scale: 1.,
        safe: [0.; 4],
    };
    let mut answers = vec![];
    for id in 2..=130 {
        let result = h.window(WindowId(id), 9, facts, WallTime(1));
        if id < 127 {
            result.unwrap();
        } else {
            answers.push(format!("{id} {result:?}"));
        }
    }
    observe("windows", answers.join(" "));
}
